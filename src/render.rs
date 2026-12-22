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
    #[serde(rename = "showBar")]
    pub show_bar: bool,
    #[serde(rename = "barPosition")]
    pub bar_position: String,
    #[serde(rename = "barThickness")]
    pub bar_thickness: u32,
    #[serde(rename = "barColor")]
    pub bar_color: String,
    #[serde(rename = "barBgColor")]
    pub bar_bg_color: String,
    #[serde(rename = "showPercent")]
    pub show_percent: bool,
    #[serde(rename = "percentPosition")]
    pub percent_position: String,
    #[serde(rename = "percentFontSize")]
    pub percent_font_size: u32,
    #[serde(rename = "percentColor")]
    pub percent_color: String,
    #[serde(rename = "showActiveBorder")]
    pub show_active_border: bool,
    #[serde(rename = "activeBorderColor")]
    pub active_border_color: String,
    #[serde(rename = "muteColor")]
    pub mute_color: String,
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
            show_bar: true,
            bar_position: "bottom".to_string(),
            bar_thickness: 14,
            bar_color: "#ff5200".to_string(),
            bar_bg_color: "#22262e".to_string(),
            show_percent: true,
            percent_position: "center".to_string(),
            percent_font_size: 38,
            percent_color: "#ffffff".to_string(),
            show_active_border: true,
            active_border_color: "#00e5ff".to_string(),
            mute_color: "#ff3b30".to_string(),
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

fn is_gif_data_uri(uri: &str) -> bool {
    uri.starts_with("data:image/gif;")
}

pub fn render_button_svg_data_uri(
    settings: &ButtonSettings,
    volume_pct: Option<u32>,
    muted: bool,
    is_default: bool,
) -> String {
    let has_icon = settings.custom_icon.starts_with("data:image/");
    let display_label = if !settings.label.trim().is_empty() {
        settings.label.trim()
    } else if !has_icon {
        default_label_for_channel(&settings.channel)
    } else {
        ""
    };

    // If the user uploaded an animated GIF with no overlays active, pass it through raw so StreamDock animates it natively.
    if is_gif_data_uri(&settings.custom_icon)
        && !settings.show_bar
        && !settings.show_percent
        && display_label.is_empty()
        && !muted
        && !(is_default && settings.show_active_border)
    {
        return settings.custom_icon.clone();
    }

    let bar_color = if muted {
        safe_color(&settings.mute_color, "#ff3b30")
    } else {
        safe_color(&settings.bar_color, "#ff5200")
    };
    let bar_bg = safe_color(&settings.bar_bg_color, "#22262e");
    let pct_color = if muted {
        safe_color(&settings.mute_color, "#ff3b30")
    } else {
        safe_color(&settings.percent_color, "#ffffff")
    };
    let active_color = safe_color(&settings.active_border_color, "#00e5ff");
    let mute_color = safe_color(&settings.mute_color, "#ff3b30");

    let thickness = settings.bar_thickness.clamp(4, 36) as f64;
    let font_size = settings.percent_font_size.clamp(12, 64);
    let pct_val = volume_pct.unwrap_or(0).min(100) as f64;
    let ratio = if muted { 0.0 } else { pct_val / 100.0 };

    let mut body = String::with_capacity(1024);
    body.push_str(r##"<rect x="0" y="0" width="144" height="144" rx="18" fill="#14171d"/>"##);

    if has_icon {
        let escaped_icon = xml_escape(&settings.custom_icon);
        body.push_str(&format!(
            r#"<image href="{escaped_icon}" x="0" y="0" width="144" height="144" preserveAspectRatio="xMidYMid slice"/>"#
        ));
        if settings.show_bar || settings.show_percent || !display_label.is_empty() {
            body.push_str(
                r##"<rect x="0" y="0" width="144" height="144" fill="#000000" fill-opacity="0.28"/>"##,
            );
        }
    }

    if muted {
        body.push_str(&format!(
            r#"<rect x="0" y="0" width="144" height="144" fill="{mute_color}" fill-opacity="0.22"/>"#
        ));
    }

    if !display_label.is_empty() {
        let label_y = if has_icon { 28 } else { 36 };
        let esc_label = xml_escape(display_label);
        body.push_str(&format!(
            r##"<text x="72" y="{label_y}" text-anchor="middle" dominant-baseline="central" font-family="Segoe UI, Arial, sans-serif" font-size="20" font-weight="700" fill="#ffffff" stroke="#000000" stroke-width="4" paint-order="stroke" stroke-linejoin="round">{esc_label}</text>"##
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
            r##"<text x="72" y="{y}" text-anchor="middle" dominant-baseline="central" font-family="Segoe UI, Arial, sans-serif" font-size="{font_size}" font-weight="800" fill="{pct_color}" stroke="#000000" stroke-width="6" paint-order="stroke" stroke-linejoin="round">{esc_text}</text>"##
        ));
    }

    if muted {
        body.push_str(&format!(
            r##"<rect x="40" y="96" width="64" height="22" rx="11" fill="{mute_color}" fill-opacity="0.92"/>
<text x="72" y="107" text-anchor="middle" dominant-baseline="central" font-family="Segoe UI, Arial, sans-serif" font-size="12" font-weight="800" fill="#ffffff">MUTE</text>"##
        ));
    }

    if settings.show_bar {
        let pad = 12.0;
        let radius = (thickness / 2.0).min(8.0);
        match settings.bar_position.as_str() {
            "top" => {
                let track_w = 144.0 - pad * 2.0;
                let fill_w = track_w * ratio;
                body.push_str(&format!(
                    r#"<rect x="{pad}" y="10" width="{track_w}" height="{thickness}" rx="{radius}" fill="{bar_bg}" fill-opacity="0.9"/>"#
                ));
                if fill_w > 0.5 {
                    body.push_str(&format!(
                        r#"<rect x="{pad}" y="10" width="{fill_w:.1}" height="{thickness}" rx="{radius}" fill="{bar_color}"/>"#
                    ));
                }
            }
            "left" => {
                let track_h = 144.0 - pad * 2.0;
                let fill_h = track_h * ratio;
                let fill_y = pad + (track_h - fill_h);
                body.push_str(&format!(
                    r#"<rect x="10" y="{pad}" width="{thickness}" height="{track_h}" rx="{radius}" fill="{bar_bg}" fill-opacity="0.9"/>"#
                ));
                if fill_h > 0.5 {
                    body.push_str(&format!(
                        r#"<rect x="10" y="{fill_y:.1}" width="{thickness}" height="{fill_h:.1}" rx="{radius}" fill="{bar_color}"/>"#
                    ));
                }
            }
            "right" => {
                let track_h = 144.0 - pad * 2.0;
                let fill_h = track_h * ratio;
                let fill_y = pad + (track_h - fill_h);
                let x = 144.0 - 10.0 - thickness;
                body.push_str(&format!(
                    r#"<rect x="{x:.1}" y="{pad}" width="{thickness}" height="{track_h}" rx="{radius}" fill="{bar_bg}" fill-opacity="0.9"/>"#
                ));
                if fill_h > 0.5 {
                    body.push_str(&format!(
                        r#"<rect x="{x:.1}" y="{fill_y:.1}" width="{thickness}" height="{fill_h:.1}" rx="{radius}" fill="{bar_color}"/>"#
                    ));
                }
            }
            _ => {
                let track_w = 144.0 - pad * 2.0;
                let fill_w = track_w * ratio;
                let y = 144.0 - 10.0 - thickness;
                body.push_str(&format!(
                    r#"<rect x="{pad}" y="{y:.1}" width="{track_w}" height="{thickness}" rx="{radius}" fill="{bar_bg}" fill-opacity="0.9"/>"#
                ));
                if fill_w > 0.5 {
                    body.push_str(&format!(
                        r#"<rect x="{pad}" y="{y:.1}" width="{fill_w:.1}" height="{thickness}" rx="{radius}" fill="{bar_color}"/>"#
                    ));
                }
            }
        }
    }

    if is_default && settings.show_active_border {
        body.push_str(&format!(
            r#"<rect x="3" y="3" width="138" height="138" rx="16" fill="none" stroke="{active_color}" stroke-width="6"/>"#
        ));
    }

    wrap_svg(&body)
}

pub fn render_action_badge_svg(
    custom_icon: &str,
    label: &str,
    subtitle: &str,
    accent_color: &str,
    muted: bool,
) -> String {
    let has_icon = custom_icon.starts_with("data:image/");

    // Raw GIF passthrough when no text overlay or mute state is requested.
    if is_gif_data_uri(custom_icon) && label.trim().is_empty() && subtitle.trim().is_empty() && !muted
    {
        return custom_icon.to_string();
    }

    let accent = safe_color(accent_color, "#ff5200");
    let mut body = String::with_capacity(768);
    body.push_str(r##"<rect x="0" y="0" width="144" height="144" rx="18" fill="#14171d"/>"##);

    if has_icon {
        let esc_icon = xml_escape(custom_icon);
        body.push_str(&format!(
            r#"<image href="{esc_icon}" x="0" y="0" width="144" height="144" preserveAspectRatio="xMidYMid slice"/>"#
        ));
        if !label.trim().is_empty() || !subtitle.trim().is_empty() {
            body.push_str(
                r##"<rect x="0" y="0" width="144" height="144" fill="#000000" fill-opacity="0.32"/>"##,
            );
        }
    }

    if muted {
        body.push_str(&format!(
            r#"<rect x="0" y="0" width="144" height="144" fill="{accent}" fill-opacity="0.28"/>"#
        ));
    }

    if !label.trim().is_empty() {
        let esc = xml_escape(label.trim());
        let y = if subtitle.trim().is_empty() { 72 } else { 58 };
        body.push_str(&format!(
            r##"<text x="72" y="{y}" text-anchor="middle" dominant-baseline="central" font-family="Segoe UI, Arial, sans-serif" font-size="22" font-weight="700" fill="#ffffff" stroke="#000000" stroke-width="5" paint-order="stroke" stroke-linejoin="round">{esc}</text>"##
        ));
    }

    if !subtitle.trim().is_empty() {
        let esc = xml_escape(subtitle.trim());
        body.push_str(&format!(
            r##"<rect x="18" y="88" width="108" height="30" rx="10" fill="{accent}" fill-opacity="0.92"/>
<text x="72" y="103" text-anchor="middle" dominant-baseline="central" font-family="Segoe UI, Arial, sans-serif" font-size="14" font-weight="800" fill="#ffffff">{esc}</text>"##
        ));
    }

    if muted {
        body.push_str(&format!(
            r#"<rect x="3" y="3" width="138" height="138" rx="16" fill="none" stroke="{accent}" stroke-width="6"/>"#
        ));
    }

    wrap_svg(&body)
}

fn wrap_svg(body: &str) -> String {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144" viewBox="0 0 144 144">
<defs><clipPath id="card"><rect x="0" y="0" width="144" height="144" rx="18"/></clipPath></defs>
<g clip-path="url(#card)">{body}</g>
</svg>"#
    );
    format!("data:image/svg+xml;base64,{}", BASE64.encode(svg.as_bytes()))
}
