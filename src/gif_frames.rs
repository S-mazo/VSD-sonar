use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use gif::{ColorOutput, DecodeOptions, DisposalMethod};
use std::io::Cursor;

const MAX_FRAMES: usize = 60;
const MIN_DELAY_MS: u64 = 100;
const MAX_DELAY_MS: u64 = 2000;

#[derive(Debug, Clone)]
pub struct GifFrame {
    pub png_data_uri: String,
    pub delay_ms: u64,
}

#[derive(Debug, Clone)]
pub struct DecodedGif {
    pub frames: Vec<GifFrame>,
}

pub fn decode_gif_data_uri(data_uri: &str) -> Option<DecodedGif> {
    let b64 = data_uri
        .strip_prefix("data:image/gif;base64,")
        .or_else(|| {
            data_uri
                .split_once(";base64,")
                .filter(|(meta, _)| meta.starts_with("data:image/gif"))
                .map(|(_, data)| data)
        })?;

    let bytes = BASE64.decode(b64.trim()).ok()?;
    let mut opts = DecodeOptions::new();
    opts.set_color_output(ColorOutput::RGBA);

    let mut decoder = opts.read_info(Cursor::new(bytes)).ok()?;
    let canvas_w = decoder.width() as usize;
    let canvas_h = decoder.height() as usize;
    if canvas_w == 0 || canvas_h == 0 || canvas_w > 1024 || canvas_h > 1024 {
        return None;
    }

    let mut canvas = vec![0u8; canvas_w * canvas_h * 4];
    let mut frames = Vec::new();
    let mut prev_dispose = DisposalMethod::Any;
    let mut prev_rect = (0usize, 0usize, 0usize, 0usize);
    let mut prev_canvas: Option<Vec<u8>> = None;

    while let Some(frame) = decoder.read_next_frame().ok()? {
        if frames.len() >= MAX_FRAMES {
            break;
        }

        // Apply disposal method from the previous frame
        match prev_dispose {
            DisposalMethod::Background => {
                let (pl, pt, pw, ph) = prev_rect;
                for y in pt..(pt + ph).min(canvas_h) {
                    for x in pl..(pl + pw).min(canvas_w) {
                        let idx = (y * canvas_w + x) * 4;
                        canvas[idx..idx + 4].fill(0);
                    }
                }
            }
            DisposalMethod::Previous => {
                if let Some(ref saved) = prev_canvas {
                    canvas.copy_from_slice(saved);
                }
            }
            _ => {}
        }

        if frame.dispose == DisposalMethod::Previous {
            prev_canvas = Some(canvas.clone());
        } else {
            prev_canvas = None;
        }

        let fl = frame.left as usize;
        let ft = frame.top as usize;
        let fw = frame.width as usize;
        let fh = frame.height as usize;

        // Alpha-blend frame buffer onto persistent canvas
        for fy in 0..fh {
            let cy = ft + fy;
            if cy >= canvas_h {
                break;
            }
            for fx in 0..fw {
                let cx = fl + fx;
                if cx >= canvas_w {
                    break;
                }
                let sidx = (fy * fw + fx) * 4;
                if sidx + 3 >= frame.buffer.len() {
                    break;
                }
                let sa = frame.buffer[sidx + 3];
                if sa == 0 {
                    continue;
                }
                let didx = (cy * canvas_w + cx) * 4;
                if sa == 255 {
                    canvas[didx..didx + 4].copy_from_slice(&frame.buffer[sidx..sidx + 4]);
                } else {
                    let alpha = sa as f32 / 255.0;
                    let inv = 1.0 - alpha;
                    for c in 0..3 {
                        canvas[didx + c] =
                            (frame.buffer[sidx + c] as f32 * alpha + canvas[didx + c] as f32 * inv)
                                .round() as u8;
                    }
                    canvas[didx + 3] = 255;
                }
            }
        }

        let delay_raw = (frame.delay as u64) * 10; // GIF delay is in centiseconds
        let delay_ms = if delay_raw == 0 {
            100
        } else {
            delay_raw.clamp(MIN_DELAY_MS, MAX_DELAY_MS)
        };

        let png_data_uri = encode_rgba_png_data_uri(&canvas, canvas_w as u32, canvas_h as u32)?;
        frames.push(GifFrame {
            png_data_uri,
            delay_ms,
        });

        prev_dispose = frame.dispose;
        prev_rect = (fl, ft, fw, fh);
    }

    if frames.is_empty() {
        None
    } else {
        Some(DecodedGif { frames })
    }
}

fn encode_rgba_png_data_uri(rgba: &[u8], width: u32, height: u32) -> Option<String> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(rgba).ok()?;
    }
    Some(format!("data:image/png;base64,{}", BASE64.encode(&out)))
}
