use crate::audio;
use crate::render::{render_button_svg_data_uri, ButtonSettings};
use crate::sonar::{ChannelVolume, SonarClient};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, Mutex};
use tokio_tungstenite::{connect_async, tungstenite::Message};

#[derive(Debug, Deserialize)]
struct IncomingEvent {
    event: String,
    #[serde(default)]
    context: String,
    #[serde(default)]
    payload: Option<IncomingPayload>,
}

#[derive(Debug, Deserialize)]
struct IncomingPayload {
    #[serde(default)]
    settings: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RenderKey {
    volume: Option<ChannelVolume>,
    is_default: bool,
    settings: ButtonSettings,
}

#[derive(Debug, Clone)]
struct ButtonInstance {
    settings: ButtonSettings,
    last_rendered: Option<RenderKey>,
}

#[derive(Debug, Serialize)]
struct RegisterMessage<'a> {
    event: &'a str,
    uuid: &'a str,
}

pub async fn run_plugin(
    port: u16,
    plugin_uuid: String,
    register_event: String,
    log: Arc<dyn Fn(&str) + Send + Sync>,
) -> Result<(), String> {
    let ws_url = format!("ws://127.0.0.1:{port}");
    log(&format!("Connecting to StreamDock WebSocket at {ws_url}"));

    let (ws_stream, _) = connect_async(&ws_url)
        .await
        .map_err(|e| format!("WebSocket connection failed: {e}"))?;

    let (mut ws_write, mut ws_read) = ws_stream.split();

    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    // Send registration immediately
    let reg = RegisterMessage {
        event: &register_event,
        uuid: &plugin_uuid,
    };
    let reg_json = serde_json::to_string(&reg)
        .map_err(|e| format!("Failed to serialize register message: {e}"))?;
    ws_write
        .send(Message::Text(reg_json.into()))
        .await
        .map_err(|e| format!("Failed to send register message: {e}"))?;
    log("Registered plugin with StreamDock");

    // Writer task
    let log_writer = log.clone();
    let writer_handle = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if let Err(e) = ws_write.send(Message::Text(msg.into())).await {
                log_writer(&format!("WebSocket send error: {e}"));
                break;
            }
        }
    });

    let buttons: Arc<Mutex<HashMap<String, ButtonInstance>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let last_volumes: Arc<Mutex<HashMap<String, ChannelVolume>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let last_default: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));

    // Shared polling task
    let buttons_poll = buttons.clone();
    let volumes_poll = last_volumes.clone();
    let default_poll = last_default.clone();
    let tx_poll = tx.clone();
    let log_poll = log.clone();

    let poll_handle = tokio::spawn(async move {
        let mut sonar = match SonarClient::new() {
            Ok(c) => c,
            Err(e) => {
                log_poll(&format!("SonarClient init failed: {e}"));
                return;
            }
        };

        loop {
            let interval_ms = {
                let map = buttons_poll.lock().await;
                if map.is_empty() {
                    500
                } else {
                    map.values()
                        .map(|b| b.settings.poll_interval_ms.clamp(150, 5000))
                        .min()
                        .unwrap_or(500)
                }
            };

            let has_buttons = !buttons_poll.lock().await.is_empty();
            if has_buttons {
                let volumes = match sonar.fetch_volumes().await {
                    Ok(v) => Some(v),
                    Err(e) => {
                        log_poll(&format!("Sonar poll error: {e}"));
                        None
                    }
                };

                let default_name = tokio::task::spawn_blocking(audio::get_default_playback_name)
                    .await
                    .ok()
                    .flatten()
                    .unwrap_or_default();

                if let Some(ref v) = volumes {
                    *volumes_poll.lock().await = v.clone();
                }
                *default_poll.lock().await = default_name.clone();

                let vol_snapshot = volumes_poll.lock().await.clone();
                let mut map = buttons_poll.lock().await;
                for (ctx, inst) in map.iter_mut() {
                    maybe_send_image(ctx, inst, &vol_snapshot, &default_name, &tx_poll);
                }
            }

            tokio::time::sleep(Duration::from_millis(interval_ms)).await;
        }
    });

    // Reader loop
    while let Some(msg_res) = ws_read.next().await {
        let msg = match msg_res {
            Ok(m) => m,
            Err(e) => {
                log(&format!("WebSocket read error: {e}"));
                break;
            }
        };

        let Message::Text(text) = msg else {
            continue;
        };

        let evt: IncomingEvent = match serde_json::from_str(&text) {
            Ok(e) => e,
            Err(e) => {
                log(&format!("Failed to parse incoming event: {e}"));
                continue;
            }
        };

        match evt.event.as_str() {
            "willAppear" => {
                let settings = parse_settings(evt.payload.as_ref().and_then(|p| p.settings.as_ref()));
                let inst = ButtonInstance {
                    settings,
                    last_rendered: None,
                };
                let mut map = buttons.lock().await;
                let entry = map.entry(evt.context.clone()).or_insert(inst);
                let vols = last_volumes.lock().await.clone();
                let def = last_default.lock().await.clone();
                maybe_send_image(&evt.context, entry, &vols, &def, &tx);

                let get_settings = json!({
                    "event": "getSettings",
                    "context": evt.context
                });
                let _ = tx.send(get_settings.to_string());
            }
            "willDisappear" => {
                buttons.lock().await.remove(&evt.context);
            }
            "didReceiveSettings" => {
                let settings = parse_settings(evt.payload.as_ref().and_then(|p| p.settings.as_ref()));
                let vols = last_volumes.lock().await.clone();
                let def = last_default.lock().await.clone();
                let mut map = buttons.lock().await;
                if let Some(inst) = map.get_mut(&evt.context) {
                    inst.settings = settings;
                    inst.last_rendered = None;
                    maybe_send_image(&evt.context, inst, &vols, &def, &tx);
                }
            }
            "keyDown" => {
                let channel = {
                    let map = buttons.lock().await;
                    map.get(&evt.context)
                        .map(|b| b.settings.channel.clone())
                        .unwrap_or_else(|| "game".to_string())
                };
                let log_click = log.clone();
                let buttons_click = buttons.clone();
                let volumes_click = last_volumes.clone();
                let default_click = last_default.clone();
                let tx_click = tx.clone();

                tokio::spawn(async move {
                    let ch = channel.clone();
                    let res = tokio::task::spawn_blocking(move || {
                        audio::set_default_playback_by_channel(&ch)
                    })
                    .await;

                    match res {
                        Ok(Ok(name)) => {
                            log_click(&format!("Switched default playback to '{name}' ({channel})"));
                            *default_click.lock().await = name.clone();
                            let vols = volumes_click.lock().await.clone();
                            let mut map = buttons_click.lock().await;
                            for (ctx, inst) in map.iter_mut() {
                                maybe_send_image(ctx, inst, &vols, &name, &tx_click);
                            }
                        }
                        Ok(Err(e)) => {
                            log_click(&format!("Failed to switch default for '{channel}': {e}"));
                        }
                        Err(e) => {
                            log_click(&format!("Join error switching default for '{channel}': {e}"));
                        }
                    }
                });
            }
            _ => {}
        }
    }

    poll_handle.abort();
    drop(tx);
    let _ = writer_handle.await;
    Ok(())
}

fn parse_settings(raw: Option<&Value>) -> ButtonSettings {
    match raw {
        Some(v) if v.is_object() => {
            serde_json::from_value(v.clone()).unwrap_or_default()
        }
        _ => ButtonSettings::default(),
    }
}

fn maybe_send_image(
    context: &str,
    inst: &mut ButtonInstance,
    volumes: &HashMap<String, ChannelVolume>,
    default_name: &str,
    tx: &mpsc::UnboundedSender<String>,
) {
    let vol = volumes.get(&inst.settings.channel).copied();
    let is_default = audio::channel_matches_default(&inst.settings.channel, default_name);
    let key = RenderKey {
        volume: vol,
        is_default,
        settings: inst.settings.clone(),
    };

    if inst.last_rendered.as_ref() == Some(&key) {
        return;
    }

    let svg_uri = render_button_svg_data_uri(
        &inst.settings,
        vol.map(|v| v.volume_pct),
        vol.map(|v| v.muted).unwrap_or(false),
        is_default,
    );

    let payload = json!({
        "event": "setImage",
        "context": context,
        "payload": {
            "image": svg_uri,
            "target": 0
        }
    });

    if tx.send(payload.to_string()).is_ok() {
        inst.last_rendered = Some(key);
    }
}
