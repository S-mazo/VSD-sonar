use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonSettings {
    pub channel: String,
    pub label: String,
    pub language: String,
    #[serde(rename = "customIcon")]
    pub custom_icon: String,
    // Typography (all actions)
    #[serde(rename = "fontFamily")]
    pub font_family: String,
    #[serde(rename = "fontWeight")]
    pub font_weight: String,
    #[serde(rename = "labelFontSize")]
    pub label_font_size: u32,
    #[serde(rename = "labelColor")]
    pub label_color: String,
    // Volume bar (channel action)
    #[serde(rename = "showBar")]
    pub show_bar: bool,
    #[serde(rename = "barStyle")]
    pub bar_style: String,
    #[serde(rename = "barPosition")]
    pub bar_position: String,
    #[serde(rename = "barThickness")]
    pub bar_thickness: u32,
    #[serde(rename = "barRadius")]
    pub bar_radius: u32,
    #[serde(rename = "barPadding")]
    pub bar_padding: u32,
    #[serde(rename = "barColor")]
    pub bar_color: String,
    #[serde(rename = "barColor2")]
    pub bar_color2: String,
    #[serde(rename = "barBgColor")]
    pub bar_bg_color: String,
    // Percentage (channel action)
    #[serde(rename = "showPercent")]
    pub show_percent: bool,
    #[serde(rename = "percentPosition")]
    pub percent_position: String,
    #[serde(rename = "percentFontSize")]
    pub percent_font_size: u32,
    #[serde(rename = "percentColor")]
    pub percent_color: String,
    // Active / Mute states
    #[serde(rename = "showActiveBorder")]
    pub show_active_border: bool,
    #[serde(rename = "activeBorderColor")]
    pub active_border_color: String,
    #[serde(rename = "muteColor")]
    pub mute_color: String,
    #[serde(rename = "unmuteColor")]
    pub unmute_color: String,
    #[serde(rename = "muteText")]
    pub mute_text: String,
    #[serde(rename = "unmuteText")]
    pub unmute_text: String,
    #[serde(rename = "showMuteBorder")]
    pub show_mute_border: bool,
    #[serde(rename = "muteTintOpacity")]
    pub mute_tint_opacity: u32,
    #[serde(rename = "pollIntervalMs")]
    pub poll_interval_ms: u64,
    // Set volume action
    #[serde(rename = "volumeMode")]
    pub volume_mode: String,
    #[serde(rename = "targetVolume")]
    pub target_volume: u32,
    #[serde(rename = "volumeStep")]
    pub volume_step: i32,
    // Switch output/input actions
    #[serde(rename = "redirectionChannel")]
    pub redirection_channel: String,
    #[serde(rename = "deviceId")]
    pub device_id: String,
    #[serde(rename = "secondaryDeviceId")]
    pub secondary_device_id: String,
    #[serde(rename = "deviceLabel")]
    pub device_label: String,
    // Load preset action
    #[serde(rename = "presetId")]
    pub preset_id: String,
    #[serde(rename = "presetName")]
    pub preset_name: String,
    // Shared badge appearance
    #[serde(rename = "accentColor")]
    pub accent_color: String,
}

impl Default for ButtonSettings {
    fn default() -> Self {
        Self {
            channel: "game".to_string(),
            label: String::new(),
            language: "auto".to_string(),
            custom_icon: String::new(),
            font_family: "Segoe UI".to_string(),
            font_weight: "700".to_string(),
            label_font_size: 20,
            label_color: "#ffffff".to_string(),
            show_bar: true,
            bar_style: "solid".to_string(),
            bar_position: "bottom".to_string(),
            bar_thickness: 14,
            bar_radius: 7,
            bar_padding: 12,
            bar_color: "#ff5200".to_string(),
            bar_color2: "#00e5ff".to_string(),
            bar_bg_color: "#22262e".to_string(),
            show_percent: true,
            percent_position: "center".to_string(),
            percent_font_size: 38,
            percent_color: "#ffffff".to_string(),
            show_active_border: true,
            active_border_color: "#00e5ff".to_string(),
            mute_color: "#ff3b30".to_string(),
            unmute_color: "#22c55e".to_string(),
            mute_text: "MUTE".to_string(),
            unmute_text: "ON".to_string(),
            show_mute_border: true,
            mute_tint_opacity: 28,
            poll_interval_ms: 500,
            volume_mode: "set".to_string(),
            target_volume: 50,
            volume_step: 5,
            redirection_channel: "all".to_string(),
            device_id: String::new(),
            secondary_device_id: String::new(),
            device_label: String::new(),
            preset_id: String::new(),
            preset_name: String::new(),
            accent_color: "#ff5200".to_string(),
        }
    }
}

pub fn default_label_for_channel(channel: &str) -> &'static str {
    match channel {
        "master" => "Master",
        "game" => "Gaming",
        "chatRender" => "Chat",
        "media" => "Media",
        "aux" => "Aux",
        "chatCapture" => "Mic",
        _ => "Sonar",
    }
}

pub fn is_gif_data_uri(uri: &str) -> bool {
    uri.starts_with("data:image/gif;")
}

fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn safe_color(value: &str, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    if trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '#' | '(' | ')' | ',' | '.' | '%' | ' '))
    {
        trimmed.to_string()
    } else {
        fallback.to_string()
    }
}

fn safe_font_family(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return "Segoe UI, Arial, sans-serif".to_string();
    }
    let clean: String = trimmed
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .collect();
    if clean.is_empty() {
        "Segoe UI, Arial, sans-serif".to_string()
    } else {
        format!("{clean}, Arial, sans-serif")
    }
}

fn safe_font_weight(value: &str) -> &'static str {
    match value.trim() {
        "400" => "400",
        "500" => "500",
        "600" => "600",
        "700" => "700",
        "800" => "800",
        "900" => "900",
        _ => "700",
    }
}

pub fn render_button_svg_data_uri(
    settings: &ButtonSettings,
    volume_pct: Option<u32>,
    muted: bool,
    is_default: bool,
) -> (String, String) {
    // When using an animated GIF, return it raw so StreamDock animates it natively,
    // and send the live volume/mute text via setTitle overlay.
    if is_gif_data_uri(&settings.custom_icon) {
        let title = if muted {
            settings.mute_text.trim().to_string()
        } else if settings.show_percent {
            match volume_pct {
                Some(v) => format!("{v}%"),
                None => "--%".to_string(),
            }
        } else if !settings.label.trim().is_empty() {
            settings.label.trim().to_string()
        } else {
            String::new()
        };
        return (settings.custom_icon.clone(), title);
    }

    let has_icon = settings.custom_icon.starts_with("data:image/");
    let display_label = if !settings.label.trim().is_empty() {
        settings.label.trim()
    } else if !has_icon {
        default_label_for_channel(&settings.channel)
    } else {
        ""
    };

    let bar_color = if muted {
        safe_color(&settings.mute_color, "#ff3b30")
    } else {
        safe_color(&settings.bar_color, "#ff5200")
    };
    let bar_color2 = if muted {
        bar_color.clone()
    } else {
        safe_color(&settings.bar_color2, "#00e5ff")
    };
    let bar_bg = safe_color(&settings.bar_bg_color, "#22262e");
    let pct_color = if muted {
        safe_color(&settings.mute_color, "#ff3b30")
    } else {
        safe_color(&settings.percent_color, "#ffffff")
    };
    let label_color = safe_color(&settings.label_color, "#ffffff");
    let active_color = safe_color(&settings.active_border_color, "#00e5ff");
    let mute_color = safe_color(&settings.mute_color, "#ff3b30");
    let font_family = safe_font_family(&settings.font_family);
    let font_weight = safe_font_weight(&settings.font_weight);
    let label_font_size = settings.label_font_size.clamp(10, 40);

    let thickness = settings.bar_thickness.clamp(4, 36) as f64;
    let radius = (settings.bar_radius.min(18) as f64).min(thickness / 2.0);
    let pad = settings.bar_padding.clamp(4, 32) as f64;
    let pct_font_size = settings.percent_font_size.clamp(12, 64);
    let pct_val = volume_pct.unwrap_or(0).min(100) as f64;
    let ratio = if muted { 0.0 } else { pct_val / 100.0 };
    let tint_opacity = (settings.mute_tint_opacity.min(80) as f64) / 100.0;

    let mut defs = String::from(
        r#"<clipPath id="card"><rect x="0" y="0" width="144" height="144" rx="18"/></clipPath>"#,
    );
    let fill_ref = if settings.bar_style == "gradient" && !muted {
        let is_vertical = matches!(settings.bar_position.as_str(), "left" | "right");
        let (x1, y1, x2, y2) = if is_vertical {
            ("0%", "100%", "0%", "0%")
        } else {
            ("0%", "0%", "100%", "0%")
        };
        defs.push_str(&format!(
            r#"<linearGradient id="barGrad" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"><stop offset="0%" stop-color="{bar_color}"/><stop offset="100%" stop-color="{bar_color2}"/></linearGradient>"#
        ));
        "url(#barGrad)".to_string()
    } else {
        bar_color.clone()
    };

    let mut body = String::with_capacity(1400);
    body.push_str(r##"<rect x="0" y="0" width="144" height="144" rx="18" fill="#14171d"/>"##);

    if has_icon {
        let escaped_icon = xml_escape(&settings.custom_icon);
        body.push_str(&format!(
            r#"<image href="{escaped_icon}" xlink:href="{escaped_icon}" x="0" y="0" width="144" height="144" preserveAspectRatio="xMidYMid slice"/>"#
        ));
        if settings.show_bar || settings.show_percent || !display_label.is_empty() {
            body.push_str(
                r##"<rect x="0" y="0" width="144" height="144" fill="#000000" fill-opacity="0.28"/>"##,
            );
        }
    }

    if muted && tint_opacity > 0.0 {
        body.push_str(&format!(
            r#"<rect x="0" y="0" width="144" height="144" fill="{mute_color}" fill-opacity="{tint_opacity:.2}"/>"#
        ));
    }

    if !display_label.is_empty() {
        let label_y = if has_icon { 28 } else { 36 };
        let esc_label = xml_escape(display_label);
        body.push_str(&format!(
            r##"<text x="72" y="{label_y}" text-anchor="middle" dominant-baseline="central" font-family="{font_family}" font-size="{label_font_size}" font-weight="{font_weight}" fill="{label_color}" stroke="#000000" stroke-width="4" paint-order="stroke" stroke-linejoin="round">{esc_label}</text>"##
        ));
    }

    if settings.show_percent {
        let text = match volume_pct {
            Some(v) => format!("{v}%"),
            None => "--%".to_string(),
        };
        let y = match settings.percent_position.as_str() {
            "top" => 36,
            "bottom" => 104,
            _ => {
                if !has_icon && !display_label.is_empty() {
                    78
                } else {
                    72
                }
            }
        };
        let esc_text = xml_escape(&text);
        body.push_str(&format!(
            r##"<text x="72" y="{y}" text-anchor="middle" dominant-baseline="central" font-family="{font_family}" font-size="{pct_font_size}" font-weight="800" fill="{pct_color}" stroke="#000000" stroke-width="6" paint-order="stroke" stroke-linejoin="round">{esc_text}</text>"##
        ));
    }

    if muted {
        let mtext = if settings.mute_text.trim().is_empty() {
            "MUTE"
        } else {
            settings.mute_text.trim()
        };
        let esc_m = xml_escape(mtext);
        body.push_str(&format!(
            r##"<rect x="36" y="96" width="72" height="22" rx="11" fill="{mute_color}" fill-opacity="0.94"/>
<text x="72" y="107" text-anchor="middle" dominant-baseline="central" font-family="{font_family}" font-size="12" font-weight="800" fill="#ffffff">{esc_m}</text>"##
        ));
    }

    if settings.show_bar {
        let segmented = settings.bar_style == "segmented";
        let seg_count = 10usize;
        let seg_gap = 3.0;
        let active_segs = (ratio * seg_count as f64).round() as usize;

        match settings.bar_position.as_str() {
            "top" => {
                let track_w = 144.0 - pad * 2.0;
                if segmented {
                    let seg_w = (track_w - seg_gap * (seg_count - 1) as f64) / seg_count as f64;
                    for i in 0..seg_count {
                        let sx = pad + i as f64 * (seg_w + seg_gap);
                        let col = if i < active_segs { &bar_color } else { &bar_bg };
                        body.push_str(&format!(
                            r#"<rect x="{sx:.1}" y="10" width="{seg_w:.1}" height="{thickness}" rx="{radius}" fill="{col}" fill-opacity="0.92"/>"#
                        ));
                    }
                } else {
                    let fill_w = track_w * ratio;
                    body.push_str(&format!(
                        r#"<rect x="{pad}" y="10" width="{track_w}" height="{thickness}" rx="{radius}" fill="{bar_bg}" fill-opacity="0.9"/>"#
                    ));
                    if fill_w > 0.5 {
                        body.push_str(&format!(
                            r#"<rect x="{pad}" y="10" width="{fill_w:.1}" height="{thickness}" rx="{radius}" fill="{fill_ref}"/>"#
                        ));
                    }
                }
            }
            "left" => {
                let track_h = 144.0 - pad * 2.0;
                if segmented {
                    let seg_h = (track_h - seg_gap * (seg_count - 1) as f64) / seg_count as f64;
                    for i in 0..seg_count {
                        let sy = 144.0 - pad - seg_h - i as f64 * (seg_h + seg_gap);
                        let col = if i < active_segs { &bar_color } else { &bar_bg };
                        body.push_str(&format!(
                            r#"<rect x="10" y="{sy:.1}" width="{thickness}" height="{seg_h:.1}" rx="{radius}" fill="{col}" fill-opacity="0.92"/>"#
                        ));
                    }
                } else {
                    let fill_h = track_h * ratio;
                    let fill_y = pad + (track_h - fill_h);
                    body.push_str(&format!(
                        r#"<rect x="10" y="{pad}" width="{thickness}" height="{track_h}" rx="{radius}" fill="{bar_bg}" fill-opacity="0.9"/>"#
                    ));
                    if fill_h > 0.5 {
                        body.push_str(&format!(
                            r#"<rect x="10" y="{fill_y:.1}" width="{thickness}" height="{fill_h:.1}" rx="{radius}" fill="{fill_ref}"/>"#
                        ));
                    }
                }
            }
            "right" => {
                let track_h = 144.0 - pad * 2.0;
                let x = 144.0 - 10.0 - thickness;
                if segmented {
                    let seg_h = (track_h - seg_gap * (seg_count - 1) as f64) / seg_count as f64;
                    for i in 0..seg_count {
                        let sy = 144.0 - pad - seg_h - i as f64 * (seg_h + seg_gap);
                        let col = if i < active_segs { &bar_color } else { &bar_bg };
                        body.push_str(&format!(
                            r#"<rect x="{x:.1}" y="{sy:.1}" width="{thickness}" height="{seg_h:.1}" rx="{radius}" fill="{col}" fill-opacity="0.92"/>"#
                        ));
                    }
                } else {
                    let fill_h = track_h * ratio;
                    let fill_y = pad + (track_h - fill_h);
                    body.push_str(&format!(
                        r#"<rect x="{x:.1}" y="{pad}" width="{thickness}" height="{track_h}" rx="{radius}" fill="{bar_bg}" fill-opacity="0.9"/>"#
                    ));
                    if fill_h > 0.5 {
                        body.push_str(&format!(
                            r#"<rect x="{x:.1}" y="{fill_y:.1}" width="{thickness}" height="{fill_h:.1}" rx="{radius}" fill="{fill_ref}"/>"#
                        ));
                    }
                }
            }
            _ => {
                let track_w = 144.0 - pad * 2.0;
                let y = 144.0 - 10.0 - thickness;
                if segmented {
                    let seg_w = (track_w - seg_gap * (seg_count - 1) as f64) / seg_count as f64;
                    for i in 0..seg_count {
                        let sx = pad + i as f64 * (seg_w + seg_gap);
                        let col = if i < active_segs { &bar_color } else { &bar_bg };
                        body.push_str(&format!(
                            r#"<rect x="{sx:.1}" y="{y:.1}" width="{seg_w:.1}" height="{thickness}" rx="{radius}" fill="{col}" fill-opacity="0.92"/>"#
                        ));
                    }
                } else {
                    let fill_w = track_w * ratio;
                    body.push_str(&format!(
                        r#"<rect x="{pad}" y="{y:.1}" width="{track_w}" height="{thickness}" rx="{radius}" fill="{bar_bg}" fill-opacity="0.9"/>"#
                    ));
                    if fill_w > 0.5 {
                        body.push_str(&format!(
                            r#"<rect x="{pad}" y="{y:.1}" width="{fill_w:.1}" height="{thickness}" rx="{radius}" fill="{fill_ref}"/>"#
                        ));
                    }
                }
            }
        }
    }

    if is_default && settings.show_active_border {
        body.push_str(&format!(
            r#"<rect x="3" y="3" width="138" height="138" rx="16" fill="none" stroke="{active_color}" stroke-width="6"/>"#
        ));
    }

    (wrap_svg(&defs, &body), String::new())
}

pub fn render_action_badge_svg(
    settings: &ButtonSettings,
    label: &str,
    subtitle: &str,
    accent_color: &str,
    muted: bool,
    show_border: bool,
    tint_opacity_pct: u32,
) -> (String, String) {
    // Raw GIF passthrough + native StreamDock setTitle overlay.
    if is_gif_data_uri(&settings.custom_icon) {
        let title = if !subtitle.trim().is_empty() {
            subtitle.trim().to_string()
        } else if !label.trim().is_empty() {
            label.trim().to_string()
        } else {
            String::new()
        };
        return (settings.custom_icon.clone(), title);
    }

    let has_icon = settings.custom_icon.starts_with("data:image/");
    let accent = safe_color(accent_color, "#ff5200");
    let label_color = safe_color(&settings.label_color, "#ffffff");
    let font_family = safe_font_family(&settings.font_family);
    let font_weight = safe_font_weight(&settings.font_weight);
    let label_font_size = settings.label_font_size.clamp(10, 40);
    let tint_opacity = (tint_opacity_pct.min(80) as f64) / 100.0;

    let defs =
        r#"<clipPath id="card"><rect x="0" y="0" width="144" height="144" rx="18"/></clipPath>"#;

    let mut body = String::with_capacity(768);
    body.push_str(r##"<rect x="0" y="0" width="144" height="144" rx="18" fill="#14171d"/>"##);

    if has_icon {
        let esc_icon = xml_escape(&settings.custom_icon);
        body.push_str(&format!(
            r#"<image href="{esc_icon}" xlink:href="{esc_icon}" x="0" y="0" width="144" height="144" preserveAspectRatio="xMidYMid slice"/>"#
        ));
        if !label.trim().is_empty() || !subtitle.trim().is_empty() {
            body.push_str(
                r##"<rect x="0" y="0" width="144" height="144" fill="#000000" fill-opacity="0.32"/>"##,
            );
        }
    }

    if muted && tint_opacity > 0.0 {
        body.push_str(&format!(
            r#"<rect x="0" y="0" width="144" height="144" fill="{accent}" fill-opacity="{tint_opacity:.2}"/>"#
        ));
    }

    if !label.trim().is_empty() {
        let esc = xml_escape(label.trim());
        let y = if subtitle.trim().is_empty() { 72 } else { 58 };
        body.push_str(&format!(
            r##"<text x="72" y="{y}" text-anchor="middle" dominant-baseline="central" font-family="{font_family}" font-size="{label_font_size}" font-weight="{font_weight}" fill="{label_color}" stroke="#000000" stroke-width="5" paint-order="stroke" stroke-linejoin="round">{esc}</text>"##
        ));
    }

    if !subtitle.trim().is_empty() {
        let esc = xml_escape(subtitle.trim());
        body.push_str(&format!(
            r##"<rect x="18" y="88" width="108" height="30" rx="10" fill="{accent}" fill-opacity="0.92"/>
<text x="72" y="103" text-anchor="middle" dominant-baseline="central" font-family="{font_family}" font-size="14" font-weight="800" fill="#ffffff">{esc}</text>"##
        ));
    }

    if show_border {
        body.push_str(&format!(
            r#"<rect x="3" y="3" width="138" height="138" rx="16" fill="none" stroke="{accent}" stroke-width="6"/>"#
        ));
    }

    (wrap_svg(defs, &body), String::new())
}

fn wrap_svg(defs: &str, body: &str) -> String {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="144" height="144" viewBox="0 0 144 144">
<defs>{defs}</defs>
<g clip-path="url(#card)">{body}</g>
</svg>"#
    );
    format!("data:image/svg+xml;base64,{}", BASE64.encode(svg.as_bytes()))
}
