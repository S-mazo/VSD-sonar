use crate::audio;
use crate::gif_frames::{decode_gif_data_uri, DecodedGif};
use crate::render::{
    default_label_for_channel, is_gif_data_uri, render_action_badge_svg,
    render_button_svg_data_uri, ButtonSettings,
};
use crate::sonar::{map_redirection_id, ChannelVolume, SonarClient};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, Mutex};
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub const ACTION_CHANNEL: &str = "com.smazo.sonar-volume.channel";
pub const ACTION_MUTE: &str = "com.smazo.sonar-volume.mute";
pub const ACTION_SET_VOLUME: &str = "com.smazo.sonar-volume.set-volume";
pub const ACTION_SWITCH_OUTPUT: &str = "com.smazo.sonar-volume.switch-output";
pub const ACTION_SWITCH_INPUT: &str = "com.smazo.sonar-volume.switch-input";
pub const ACTION_LOAD_PRESET: &str = "com.smazo.sonar-volume.load-preset";

#[derive(Debug, Deserialize)]
struct IncomingEvent {
    event: String,
    #[serde(default)]
    action: String,
    #[serde(default)]
    context: String,
    #[serde(default)]
    payload: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RenderKey {
    action: String,
    volume: Option<ChannelVolume>,
    is_default: bool,
    gif_frame_idx: usize,
    settings: ButtonSettings,
}

#[derive(Debug, Clone)]
struct ButtonInstance {
    action: String,
    settings: ButtonSettings,
    gif_cache: Option<(String, DecodedGif)>,
    gif_frame_idx: usize,
    gif_next_tick: Instant,
    last_rendered: Option<RenderKey>,
}

impl ButtonInstance {
    fn new(action: String, settings: ButtonSettings) -> Self {
        let mut inst = Self {
            action,
            settings,
            gif_cache: None,
            gif_frame_idx: 0,
            gif_next_tick: Instant::now(),
            last_rendered: None,
        };
        inst.ensure_gif_cache();
        inst
    }

    fn ensure_gif_cache(&mut self) {
        if !is_gif_data_uri(&self.settings.custom_icon) {
            self.gif_cache = None;
            self.gif_frame_idx = 0;
            return;
        }
        let already = self
            .gif_cache
            .as_ref()
            .is_some_and(|(src, _)| src == &self.settings.custom_icon);
        if already {
            return;
        }
        if let Some(decoded) = decode_gif_data_uri(&self.settings.custom_icon) {
            let first_delay = decoded.frames.first().map(|f| f.delay_ms).unwrap_or(100);
            self.gif_cache = Some((self.settings.custom_icon.clone(), decoded));
            self.gif_frame_idx = 0;
            self.gif_next_tick = Instant::now() + Duration::from_millis(first_delay);
        } else {
            self.gif_cache = None;
            self.gif_frame_idx = 0;
        }
    }

    fn current_gif_frame(&self) -> Option<&str> {
        let (_, decoded) = self.gif_cache.as_ref()?;
        let frame = decoded.frames.get(self.gif_frame_idx).or_else(|| decoded.frames.first())?;
        Some(frame.png_data_uri.as_str())
    }

    fn has_animated_gif(&self) -> bool {
        self.gif_cache
            .as_ref()
            .is_some_and(|(_, d)| d.frames.len() > 1)
    }

    fn advance_gif_if_due(&mut self, now: Instant) -> bool {
        let Some((_, ref decoded)) = self.gif_cache else {
            return false;
        };
        if decoded.frames.len() <= 1 || now < self.gif_next_tick {
            return false;
        }
        self.gif_frame_idx = (self.gif_frame_idx + 1) % decoded.frames.len();
        let delay = decoded.frames[self.gif_frame_idx].delay_ms;
        self.gif_next_tick = now + Duration::from_millis(delay);
        true
    }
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
    let sonar = Arc::new(Mutex::new(SonarClient::new()?));

    // Shared polling task — only runs HTTP polling when at least one live button (channel or mute) is visible.
    let buttons_poll = buttons.clone();
    let volumes_poll = last_volumes.clone();
    let default_poll = last_default.clone();
    let sonar_poll = sonar.clone();
    let tx_poll = tx.clone();
    let log_poll = log.clone();

    let poll_handle = tokio::spawn(async move {
        loop {
            let (needs_poll, interval_ms) = {
                let map = buttons_poll.lock().await;
                let live = map
                    .values()
                    .filter(|b| b.action == ACTION_CHANNEL || b.action == ACTION_MUTE)
                    .collect::<Vec<_>>();
                if live.is_empty() {
                    (false, 500)
                } else {
                    let min_ms = live
                        .iter()
                        .map(|b| b.settings.poll_interval_ms.clamp(150, 5000))
                        .min()
                        .unwrap_or(500);
                    (true, min_ms)
                }
            };

            if needs_poll {
                refresh_all_live(
                    &sonar_poll,
                    &buttons_poll,
                    &volumes_poll,
                    &default_poll,
                    &tx_poll,
                    &log_poll,
                )
                .await;
            }

            tokio::time::sleep(Duration::from_millis(interval_ms)).await;
        }
    });

    // Animated GIF frame ticker — wakes every 50 ms only when an animated GIF button is visible.
    let buttons_anim = buttons.clone();
    let volumes_anim = last_volumes.clone();
    let default_anim = last_default.clone();
    let tx_anim = tx.clone();
    let anim_handle = tokio::spawn(async move {
        loop {
            let has_anim = {
                let map = buttons_anim.lock().await;
                map.values().any(|b| b.has_animated_gif())
            };

            if !has_anim {
                tokio::time::sleep(Duration::from_millis(250)).await;
                continue;
            }

            let now = Instant::now();
            let vols = volumes_anim.lock().await.clone();
            let def = default_anim.lock().await.clone();
            let mut map = buttons_anim.lock().await;
            for (ctx, inst) in map.iter_mut() {
                if inst.advance_gif_if_due(now) {
                    maybe_send_image(ctx, inst, &vols, &def, &tx_anim);
                }
            }
            drop(map);

            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });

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
                let settings = parse_settings(evt.payload.as_ref().and_then(|p| p.get("settings")));
                let action = if evt.action.is_empty() {
                    ACTION_CHANNEL.to_string()
                } else {
                    evt.action.clone()
                };
                let inst = ButtonInstance::new(action, settings);
                let vols = last_volumes.lock().await.clone();
                let def = last_default.lock().await.clone();
                let mut map = buttons.lock().await;
                let entry = map.entry(evt.context.clone()).or_insert(inst);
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
                let settings = parse_settings(evt.payload.as_ref().and_then(|p| p.get("settings")));
                let vols = last_volumes.lock().await.clone();
                let def = last_default.lock().await.clone();
                let mut map = buttons.lock().await;
                if let Some(inst) = map.get_mut(&evt.context) {
                    if !evt.action.is_empty() {
                        inst.action = evt.action.clone();
                    }
                    inst.settings = settings;
                    inst.ensure_gif_cache();
                    inst.last_rendered = None;
                    maybe_send_image(&evt.context, inst, &vols, &def, &tx);
                }
            }
            "sendToPlugin" => {
                let req_type = evt
                    .payload
                    .as_ref()
                    .and_then(|p| p.get("type"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if req_type == "fetchCatalog" {
                    let sonar_cat = sonar.clone();
                    let tx_cat = tx.clone();
                    let log_cat = log.clone();
                    let action = evt.action.clone();
                    let context = evt.context.clone();
                    tokio::spawn(async move {
                        let (devices_res, presets_res) = {
                            let mut client = sonar_cat.lock().await;
                            let d = client.fetch_audio_devices().await;
                            let p = client.fetch_presets().await;
                            (d, p)
                        };
                        let mut outputs = Vec::new();
                        let mut inputs = Vec::new();
                        match devices_res {
                            Ok(list) => {
                                for d in list {
                                    if d.data_flow == "render" {
                                        outputs.push(d);
                                    } else if d.data_flow == "capture" {
                                        inputs.push(d);
                                    }
                                }
                            }
                            Err(e) => log_cat(&format!("fetch_audio_devices error: {e}")),
                        }
                        let presets = match presets_res {
                            Ok(list) => list,
                            Err(e) => {
                                log_cat(&format!("fetch_presets error: {e}"));
                                Vec::new()
                            }
                        };
                        let msg = json!({
                            "event": "sendToPropertyInspector",
                            "action": action,
                            "context": context,
                            "payload": {
                                "type": "catalog",
                                "outputs": outputs,
                                "inputs": inputs,
                                "presets": presets
                            }
                        });
                        let _ = tx_cat.send(msg.to_string());
                    });
                }
            }
            "keyDown" => {
                let info = {
                    let map = buttons.lock().await;
                    map.get(&evt.context)
                        .map(|b| (b.action.clone(), b.settings.clone()))
                };
                let Some((action, settings)) = info else {
                    continue;
                };

                let sonar_click = sonar.clone();
                let buttons_click = buttons.clone();
                let volumes_click = last_volumes.clone();
                let default_click = last_default.clone();
                let tx_click = tx.clone();
                let log_click = log.clone();
                let ctx_click = evt.context.clone();

                tokio::spawn(async move {
                    match action.as_str() {
                        ACTION_CHANNEL => {
                            let ch = settings.channel.clone();
                            let res = tokio::task::spawn_blocking(move || {
                                audio::set_default_playback_by_channel(&ch)
                            })
                            .await;
                            match res {
                                Ok(Ok(name)) => {
                                    log_click(&format!(
                                        "Switched default playback to '{name}' ({})",
                                        settings.channel
                                    ));
                                    *default_click.lock().await = name.clone();
                                    let vols = volumes_click.lock().await.clone();
                                    let mut map = buttons_click.lock().await;
                                    for (ctx, inst) in map.iter_mut() {
                                        maybe_send_image(ctx, inst, &vols, &name, &tx_click);
                                    }
                                }
                                Ok(Err(e)) => log_click(&format!(
                                    "Failed to switch default for '{}': {e}",
                                    settings.channel
                                )),
                                Err(e) => log_click(&format!("Join error: {e}")),
                            }
                        }
                        ACTION_MUTE => {
                            let current_muted = volumes_click
                                .lock()
                                .await
                                .get(&settings.channel)
                                .map(|v| v.muted)
                                .unwrap_or(false);
                            let next_muted = !current_muted;
                            let res = sonar_click
                                .lock()
                                .await
                                .set_mute(&settings.channel, next_muted)
                                .await;
                            match res {
                                Ok(()) => {
                                    log_click(&format!(
                                        "Set mute {}={next_muted}",
                                        settings.channel
                                    ));
                                    refresh_all_live(
                                        &sonar_click,
                                        &buttons_click,
                                        &volumes_click,
                                        &default_click,
                                        &tx_click,
                                        &log_click,
                                    )
                                    .await;
                                }
                                Err(e) => log_click(&format!("set_mute error: {e}")),
                            }
                        }
                        ACTION_SET_VOLUME => {
                            let target_pct = if settings.volume_mode == "adjust" {
                                let cur = {
                                    let mut client = sonar_click.lock().await;
                                    if let Ok(map) = client.fetch_volumes().await {
                                        *volumes_click.lock().await = map.clone();
                                        map.get(&settings.channel).map(|v| v.volume_pct)
                                    } else {
                                        volumes_click
                                            .lock()
                                            .await
                                            .get(&settings.channel)
                                            .map(|v| v.volume_pct)
                                    }
                                }
                                .unwrap_or(50) as i32;
                                (cur + settings.volume_step).clamp(0, 100) as u32
                            } else {
                                settings.target_volume.min(100)
                            };
                            let vol_f = target_pct as f64 / 100.0;
                            let res = sonar_click
                                .lock()
                                .await
                                .set_volume(&settings.channel, vol_f)
                                .await;
                            match res {
                                Ok(()) => {
                                    log_click(&format!(
                                        "Set volume {}={target_pct}%",
                                        settings.channel
                                    ));
                                    send_show_ok(&ctx_click, &tx_click);
                                    refresh_all_live(
                                        &sonar_click,
                                        &buttons_click,
                                        &volumes_click,
                                        &default_click,
                                        &tx_click,
                                        &log_click,
                                    )
                                    .await;
                                }
                                Err(e) => log_click(&format!("set_volume error: {e}")),
                            }
                        }
                        ACTION_SWITCH_OUTPUT => {
                            handle_switch_redirection(
                                &sonar_click,
                                &settings,
                                false,
                                &ctx_click,
                                &tx_click,
                                &log_click,
                            )
                            .await;
                        }
                        ACTION_SWITCH_INPUT => {
                            handle_switch_redirection(
                                &sonar_click,
                                &settings,
                                true,
                                &ctx_click,
                                &tx_click,
                                &log_click,
                            )
                            .await;
                        }
                        ACTION_LOAD_PRESET => {
                            if settings.preset_id.trim().is_empty() {
                                log_click("Load preset skipped: presetId is empty");
                                return;
                            }
                            let res = sonar_click
                                .lock()
                                .await
                                .select_preset(&settings.preset_id)
                                .await;
                            match res {
                                Ok(()) => {
                                    log_click(&format!(
                                        "Selected preset '{}' ({})",
                                        settings.preset_name, settings.preset_id
                                    ));
                                    send_show_ok(&ctx_click, &tx_click);
                                }
                                Err(e) => log_click(&format!("select_preset error: {e}")),
                            }
                        }
                        _ => {}
                    }
                });
            }
            _ => {}
        }
    }

    poll_handle.abort();
    anim_handle.abort();
    drop(tx);
    let _ = writer_handle.await;
    Ok(())
}

async fn handle_switch_redirection(
    sonar: &Arc<Mutex<SonarClient>>,
    settings: &ButtonSettings,
    is_input: bool,
    context: &str,
    tx: &mpsc::UnboundedSender<String>,
    log: &Arc<dyn Fn(&str) + Send + Sync>,
) {
    if settings.device_id.trim().is_empty() {
        log("Switch device skipped: deviceId is empty");
        return;
    }

    let targets: Vec<&str> = if is_input {
        vec!["mic"]
    } else if settings.redirection_channel == "all" {
        vec!["game", "chat", "media", "aux"]
    } else {
        vec![map_redirection_id(&settings.redirection_channel)]
    };

    let target_device_id = if !settings.secondary_device_id.trim().is_empty() {
        let current = sonar.lock().await.fetch_redirections().await.ok();
        let cur_id = current.and_then(|list| {
            list.into_iter()
                .find(|r| r.id == targets[0])
                .map(|r| r.device_id)
        });
        if cur_id.as_deref() == Some(settings.device_id.as_str()) {
            settings.secondary_device_id.clone()
        } else {
            settings.device_id.clone()
        }
    } else {
        settings.device_id.clone()
    };

    let mut client = sonar.lock().await;
    let mut ok_all = true;
    for ch in targets {
        if let Err(e) = client.switch_redirection(ch, &target_device_id).await {
            log(&format!("switch_redirection({ch}) error: {e}"));
            ok_all = false;
        } else {
            log(&format!("Switched redirection {ch} -> {target_device_id}"));
        }
    }
    if ok_all {
        send_show_ok(context, tx);
    }
}

async fn refresh_all_live(
    sonar: &Arc<Mutex<SonarClient>>,
    buttons: &Arc<Mutex<HashMap<String, ButtonInstance>>>,
    last_volumes: &Arc<Mutex<HashMap<String, ChannelVolume>>>,
    last_default: &Arc<Mutex<String>>,
    tx: &mpsc::UnboundedSender<String>,
    log: &Arc<dyn Fn(&str) + Send + Sync>,
) {
    let volumes = match sonar.lock().await.fetch_volumes().await {
        Ok(v) => Some(v),
        Err(e) => {
            log(&format!("Sonar poll error: {e}"));
            None
        }
    };

    let default_name = tokio::task::spawn_blocking(audio::get_default_playback_name)
        .await
        .ok()
        .flatten()
        .unwrap_or_default();

    if let Some(ref v) = volumes {
        *last_volumes.lock().await = v.clone();
    }
    *last_default.lock().await = default_name.clone();

    let vol_snapshot = last_volumes.lock().await.clone();
    let mut map = buttons.lock().await;
    for (ctx, inst) in map.iter_mut() {
        maybe_send_image(ctx, inst, &vol_snapshot, &default_name, tx);
    }
}

fn parse_settings(raw: Option<&Value>) -> ButtonSettings {
    match raw {
        Some(v) if v.is_object() => serde_json::from_value(v.clone()).unwrap_or_default(),
        _ => ButtonSettings::default(),
    }
}

fn send_show_ok(context: &str, tx: &mpsc::UnboundedSender<String>) {
    let msg = json!({
        "event": "showOk",
        "context": context
    });
    let _ = tx.send(msg.to_string());
}

fn maybe_send_image(
    context: &str,
    inst: &mut ButtonInstance,
    volumes: &HashMap<String, ChannelVolume>,
    default_name: &str,
    tx: &mpsc::UnboundedSender<String>,
) {
    let vol = if inst.action == ACTION_CHANNEL || inst.action == ACTION_MUTE {
        volumes.get(&inst.settings.channel).copied()
    } else {
        None
    };
    let is_default = if inst.action == ACTION_CHANNEL {
        audio::channel_matches_default(&inst.settings.channel, default_name)
    } else {
        false
    };

    let key = RenderKey {
        action: inst.action.clone(),
        volume: vol,
        is_default,
        gif_frame_idx: inst.gif_frame_idx,
        settings: inst.settings.clone(),
    };

    if inst.last_rendered.as_ref() == Some(&key) {
        return;
    }

    let frame_override = inst.current_gif_frame();

    let (img_uri, title) = match inst.action.as_str() {
        ACTION_CHANNEL => render_button_svg_data_uri(
            &inst.settings,
            frame_override,
            vol.map(|v| v.volume_pct),
            vol.map(|v| v.muted).unwrap_or(false),
            is_default,
        ),
        ACTION_MUTE => {
            let muted = vol.map(|v| v.muted).unwrap_or(false);
            let label = if !inst.settings.label.trim().is_empty() {
                inst.settings.label.trim()
            } else if inst.settings.custom_icon.is_empty() {
                default_label_for_channel(&inst.settings.channel)
            } else {
                ""
            };
            let subtitle = if muted {
                let mt = inst.settings.mute_text.trim();
                if mt.is_empty() { "MUTE" } else { mt }
            } else {
                let ut = inst.settings.unmute_text.trim();
                if !ut.is_empty() {
                    ut
                } else if inst.settings.custom_icon.is_empty() {
                    "ON"
                } else {
                    ""
                }
            };
            let color = if muted {
                inst.settings.mute_color.as_str()
            } else {
                inst.settings.unmute_color.as_str()
            };
            render_action_badge_svg(
                &inst.settings,
                frame_override,
                label,
                subtitle,
                color,
                muted,
                muted && inst.settings.show_mute_border,
                inst.settings.mute_tint_opacity,
            )
        }
        ACTION_SET_VOLUME => {
            let label = if !inst.settings.label.trim().is_empty() {
                inst.settings.label.trim()
            } else if inst.settings.custom_icon.is_empty() {
                default_label_for_channel(&inst.settings.channel)
            } else {
                ""
            };
            let sub = if inst.settings.volume_mode == "adjust" {
                if inst.settings.volume_step >= 0 {
                    format!("+{}%", inst.settings.volume_step)
                } else {
                    format!("{}%", inst.settings.volume_step)
                }
            } else {
                format!("{}%", inst.settings.target_volume.min(100))
            };
            let subtitle = if inst.settings.custom_icon.is_empty() || !inst.settings.label.is_empty()
            {
                sub.as_str()
            } else {
                ""
            };
            render_action_badge_svg(
                &inst.settings,
                frame_override,
                label,
                subtitle,
                &inst.settings.accent_color,
                false,
                false,
                0,
            )
        }
        ACTION_SWITCH_OUTPUT => {
            let label = if !inst.settings.label.trim().is_empty() {
                inst.settings.label.trim()
            } else if !inst.settings.device_label.trim().is_empty() {
                inst.settings.device_label.trim()
            } else if inst.settings.custom_icon.is_empty() {
                "Output"
            } else {
                ""
            };
            let sub = if inst.settings.custom_icon.is_empty() {
                if inst.settings.redirection_channel == "all" {
                    "ALL"
                } else {
                    inst.settings.redirection_channel.as_str()
                }
            } else {
                ""
            };
            render_action_badge_svg(
                &inst.settings,
                frame_override,
                label,
                sub,
                &inst.settings.accent_color,
                false,
                false,
                0,
            )
        }
        ACTION_SWITCH_INPUT => {
            let label = if !inst.settings.label.trim().is_empty() {
                inst.settings.label.trim()
            } else if !inst.settings.device_label.trim().is_empty() {
                inst.settings.device_label.trim()
            } else if inst.settings.custom_icon.is_empty() {
                "Mic"
            } else {
                ""
            };
            let sub = if inst.settings.custom_icon.is_empty() {
                "INPUT"
            } else {
                ""
            };
            render_action_badge_svg(
                &inst.settings,
                frame_override,
                label,
                sub,
                &inst.settings.accent_color,
                false,
                false,
                0,
            )
        }
        ACTION_LOAD_PRESET => {
            let label = if !inst.settings.label.trim().is_empty() {
                inst.settings.label.trim()
            } else if !inst.settings.preset_name.trim().is_empty() {
                inst.settings.preset_name.trim()
            } else if inst.settings.custom_icon.is_empty() {
                "Preset"
            } else {
                ""
            };
            let sub = if inst.settings.custom_icon.is_empty() {
                "EQ"
            } else {
                ""
            };
            render_action_badge_svg(
                &inst.settings,
                frame_override,
                label,
                sub,
                &inst.settings.accent_color,
                false,
                false,
                0,
            )
        }
        _ => return,
    };

    let img_payload = json!({
        "event": "setImage",
        "context": context,
        "payload": {
            "image": img_uri,
            "target": 0
        }
    });
    let title_payload = json!({
        "event": "setTitle",
        "context": context,
        "payload": {
            "title": title,
            "target": 0
        }
    });

    if tx.send(img_payload.to_string()).is_ok() {
        let _ = tx.send(title_payload.to_string());
        inst.last_rendered = Some(key);
    }
}
