#![windows_subsystem = "windows"]

mod audio;
mod gif_frames;
mod render;
mod sonar;
mod streamdock;

use render::{render_button_svg_data_uri, ButtonSettings};
use sonar::SonarClient;
use std::env;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Arc;

fn write_log(msg: &str) {
    let path = env::temp_dir().join("sonar-volume-plugin.log");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{msg}");
    }
}

#[derive(Default)]
struct CliArgs {
    port: Option<u16>,
    plugin_uuid: Option<String>,
    register_event: Option<String>,
    test_sonar: bool,
}

fn parse_args() -> CliArgs {
    let mut out = CliArgs::default();
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-port" => {
                if let Some(v) = args.get(i + 1) {
                    out.port = v.parse().ok();
                    i += 1;
                }
            }
            "-pluginUUID" => {
                if let Some(v) = args.get(i + 1) {
                    out.plugin_uuid = Some(v.clone());
                    i += 1;
                }
            }
            "-registerEvent" => {
                if let Some(v) = args.get(i + 1) {
                    out.register_event = Some(v.clone());
                    i += 1;
                }
            }
            "-info" => {
                i += 1;
            }
            "--test-sonar" => {
                out.test_sonar = true;
            }
            _ => {}
        }
        i += 1;
    }
    out
}

#[tokio::main]
async fn main() {
    let args = parse_args();

    if args.test_sonar {
        run_cli_test().await;
        return;
    }

    let (Some(port), Some(plugin_uuid), Some(register_event)) =
        (args.port, args.plugin_uuid, args.register_event)
    else {
        write_log("Missing required CLI arguments (-port, -pluginUUID, -registerEvent)");
        return;
    };

    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|msg| write_log(msg));
    log(&format!("Starting plugin uuid={plugin_uuid} port={port}"));

    if let Err(e) = streamdock::run_plugin(port, plugin_uuid, register_event, log.clone()).await {
        log(&format!("Plugin exited with error: {e}"));
    }
}

async fn run_cli_test() {
    let mut output = String::new();
    let mut sonar = match SonarClient::new() {
        Ok(c) => c,
        Err(e) => {
            let msg = format!("ERROR SonarClient::new: {e}\n");
            let _ = std::io::stdout().write_all(msg.as_bytes());
            write_log(&msg);
            std::process::exit(1);
        }
    };

    match sonar.discover_addr().await {
        Ok(addr) => output.push_str(&format!("Sonar URL: {addr}\n")),
        Err(e) => {
            let msg = format!("ERROR discover_addr: {e}\n");
            let _ = std::io::stdout().write_all(msg.as_bytes());
            write_log(&msg);
            std::process::exit(1);
        }
    }

    match sonar.fetch_volumes().await {
        Ok(vols) => {
            for ch in ["master", "game", "chatRender", "media", "aux", "chatCapture"] {
                match vols.get(ch) {
                    Some(v) => output.push_str(&format!(
                        "  {ch}: {}% (muted={})\n",
                        v.volume_pct, v.muted
                    )),
                    None => output.push_str(&format!("  {ch}: <missing>\n")),
                }
            }
            let default_name = audio::get_default_playback_name()
                .unwrap_or_else(|| "<unavailable>".to_string());
            output.push_str(&format!("Default playback: {default_name}\n"));

            let settings = ButtonSettings::default();
            let game = vols.get("game").copied();
            let is_default = audio::channel_matches_default("game", &default_name);
            let (svg_uri, _title) = render_button_svg_data_uri(
                &settings,
                None,
                game.map(|v| v.volume_pct),
                game.map(|v| v.muted).unwrap_or(false),
                is_default,
            );
            output.push_str(&format!("SVG data URI length: {}\n", svg_uri.len()));
        }
        Err(e) => {
            let msg = format!("ERROR fetch_volumes: {e}\n");
            let _ = std::io::stdout().write_all(msg.as_bytes());
            write_log(&msg);
            std::process::exit(1);
        }
    }

    let _ = std::io::stdout().write_all(output.as_bytes());
    let _ = std::io::stdout().flush();
    write_log(&output);
}
