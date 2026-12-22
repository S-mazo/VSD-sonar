use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

const CORE_PROPS_PATHS: &[&str] = &[
    r"C:\ProgramData\SteelSeries\SteelSeries Engine 3\coreProps.json",
    r"C:\ProgramData\SteelSeries\GG\coreProps.json",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelVolume {
    pub volume_pct: u32,
    pub muted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceInfo {
    pub id: String,
    #[serde(rename = "friendlyName")]
    pub friendly_name: String,
    #[serde(rename = "dataFlow")]
    pub data_flow: String,
    #[serde(default)]
    pub state: String,
    #[serde(rename = "isVad", default)]
    pub is_vad: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetInfo {
    pub id: String,
    pub name: String,
    #[serde(rename = "virtualAudioDevice", default)]
    pub virtual_audio_device: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RedirectionInfo {
    pub id: String,
    #[serde(rename = "deviceId")]
    pub device_id: String,
}

#[derive(Debug, Deserialize)]
struct CoreProps {
    #[serde(rename = "ggEncryptedAddress")]
    gg_encrypted_address: String,
}

#[derive(Debug, Deserialize)]
struct SubAppsResponse {
    #[serde(rename = "subApps")]
    sub_apps: SubApps,
}

#[derive(Debug, Deserialize)]
struct SubApps {
    sonar: SonarSubApp,
}

#[derive(Debug, Deserialize)]
struct SonarSubApp {
    metadata: SonarMetadata,
}

#[derive(Debug, Deserialize)]
struct SonarMetadata {
    #[serde(rename = "webServerAddress")]
    web_server_address: String,
}

#[derive(Debug, Deserialize)]
struct VolumeSettingsResponse {
    masters: MasterVolumeContainer,
    devices: HashMap<String, DeviceVolumeContainer>,
}

#[derive(Debug, Deserialize)]
struct MasterVolumeContainer {
    classic: ClassicVolume,
}

#[derive(Debug, Deserialize)]
struct DeviceVolumeContainer {
    classic: ClassicVolume,
}

#[derive(Debug, Deserialize)]
struct ClassicVolume {
    volume: f64,
    muted: bool,
}

pub struct SonarClient {
    http: reqwest::Client,
    sonar_addr: Option<String>,
}

impl SonarClient {
    pub fn new() -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .timeout(Duration::from_secs(3))
            .build()
            .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

        Ok(Self {
            http,
            sonar_addr: None,
        })
    }

    pub async fn discover_addr(&mut self) -> Result<String, String> {
        let core_path = CORE_PROPS_PATHS
            .iter()
            .find(|p| Path::new(p).exists())
            .ok_or_else(|| "SteelSeries coreProps.json not found".to_string())?;

        let raw = fs::read_to_string(core_path)
            .map_err(|e| format!("Failed to read {core_path}: {e}"))?;
        let core: CoreProps = serde_json::from_str(&raw)
            .map_err(|e| format!("Failed to parse coreProps.json: {e}"))?;

        let url = format!("https://{}/subApps", core.gg_encrypted_address);
        let resp: SubAppsResponse = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Failed to query {url}: {e}"))?
            .error_for_status()
            .map_err(|e| format!("HTTP error querying {url}: {e}"))?
            .json()
            .await
            .map_err(|e| format!("Failed to parse /subApps JSON: {e}"))?;

        let addr = resp.sub_apps.sonar.metadata.web_server_address;
        if addr.trim().is_empty() {
            return Err("Sonar webServerAddress is empty (is Sonar enabled?)".to_string());
        }

        self.sonar_addr = Some(addr.clone());
        Ok(addr)
    }

    async fn ensure_addr(&mut self) -> Result<String, String> {
        match self.sonar_addr.clone() {
            Some(a) => Ok(a),
            None => self.discover_addr().await,
        }
    }

    pub async fn fetch_volumes(&mut self) -> Result<HashMap<String, ChannelVolume>, String> {
        let addr = self.ensure_addr().await?;
        match self.fetch_volumes_from(&addr).await {
            Ok(map) => Ok(map),
            Err(first_err) => {
                let new_addr = self.discover_addr().await.map_err(|disc_err| {
                    format!("{first_err}; rediscovery failed: {disc_err}")
                })?;
                self.fetch_volumes_from(&new_addr).await
            }
        }
    }

    async fn fetch_volumes_from(
        &self,
        addr: &str,
    ) -> Result<HashMap<String, ChannelVolume>, String> {
        let url = format!("{}/volumeSettings/classic", addr.trim_end_matches('/'));
        let resp: VolumeSettingsResponse = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Failed to query {url}: {e}"))?
            .error_for_status()
            .map_err(|e| format!("HTTP error querying {url}: {e}"))?
            .json()
            .await
            .map_err(|e| format!("Failed to parse volumeSettings JSON: {e}"))?;

        let mut out = HashMap::new();
        out.insert(
            "master".to_string(),
            ChannelVolume {
                volume_pct: to_pct(resp.masters.classic.volume),
                muted: resp.masters.classic.muted,
            },
        );
        for (k, v) in resp.devices {
            out.insert(
                k,
                ChannelVolume {
                    volume_pct: to_pct(v.classic.volume),
                    muted: v.classic.muted,
                },
            );
        }
        Ok(out)
    }

    pub async fn set_mute(&mut self, channel: &str, muted: bool) -> Result<(), String> {
        let path = format!("volumeSettings/classic/{channel}/Mute/{muted}");
        self.put_with_retry(&path).await
    }

    pub async fn set_volume(&mut self, channel: &str, volume_0_to_1: f64) -> Result<(), String> {
        let clamped = volume_0_to_1.clamp(0.0, 1.0);
        let path = format!("volumeSettings/classic/{channel}/Volume/{clamped:.2}");
        self.put_with_retry(&path).await
    }

    pub async fn fetch_audio_devices(&mut self) -> Result<Vec<AudioDeviceInfo>, String> {
        let addr = self.ensure_addr().await?;
        let devices: Vec<AudioDeviceInfo> = match self.get_json(&addr, "audioDevices").await {
            Ok(v) => v,
            Err(_) => {
                let new_addr = self.discover_addr().await?;
                self.get_json(&new_addr, "audioDevices").await?
            }
        };
        Ok(devices
            .into_iter()
            .filter(|d| d.state == "active" && !d.is_vad)
            .collect())
    }

    pub async fn fetch_redirections(&mut self) -> Result<Vec<RedirectionInfo>, String> {
        let addr = self.ensure_addr().await?;
        match self.get_json(&addr, "classicRedirections").await {
            Ok(v) => Ok(v),
            Err(_) => {
                let new_addr = self.discover_addr().await?;
                self.get_json(&new_addr, "classicRedirections").await
            }
        }
    }

    pub async fn switch_redirection(
        &mut self,
        redirection_id: &str,
        device_id: &str,
    ) -> Result<(), String> {
        let mapped = map_redirection_id(redirection_id);
        let encoded = percent_encode_path_segment(device_id);
        let path = format!("classicRedirections/{mapped}/deviceId/{encoded}");
        self.put_with_retry(&path).await
    }

    pub async fn fetch_presets(&mut self) -> Result<Vec<PresetInfo>, String> {
        let addr = self.ensure_addr().await?;
        match self.get_json(&addr, "configs").await {
            Ok(v) => Ok(v),
            Err(_) => {
                let new_addr = self.discover_addr().await?;
                self.get_json(&new_addr, "configs").await
            }
        }
    }

    pub async fn select_preset(&mut self, config_id: &str) -> Result<(), String> {
        let encoded = percent_encode_path_segment(config_id);
        let path = format!("configs/{encoded}/select");
        self.put_with_retry(&path).await
    }

    async fn get_json<T: for<'de> Deserialize<'de>>(
        &self,
        addr: &str,
        path: &str,
    ) -> Result<T, String> {
        let url = format!("{}/{}", addr.trim_end_matches('/'), path);
        self.http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("GET {url} failed: {e}"))?
            .error_for_status()
            .map_err(|e| format!("GET {url} HTTP error: {e}"))?
            .json()
            .await
            .map_err(|e| format!("GET {url} parse error: {e}"))
    }

    async fn put_with_retry(&mut self, path: &str) -> Result<(), String> {
        let addr = self.ensure_addr().await?;
        match self.put_once(&addr, path).await {
            Ok(()) => Ok(()),
            Err(first_err) => {
                let new_addr = self.discover_addr().await.map_err(|disc_err| {
                    format!("{first_err}; rediscovery failed: {disc_err}")
                })?;
                self.put_once(&new_addr, path).await
            }
        }
    }

    async fn put_once(&self, addr: &str, path: &str) -> Result<(), String> {
        let url = format!("{}/{}", addr.trim_end_matches('/'), path);
        self.http
            .put(&url)
            .send()
            .await
            .map_err(|e| format!("PUT {url} failed: {e}"))?
            .error_for_status()
            .map_err(|e| format!("PUT {url} HTTP error: {e}"))?;
        Ok(())
    }
}

pub fn map_redirection_id(channel: &str) -> &str {
    match channel {
        "chatRender" => "chat",
        "chatCapture" => "mic",
        other => other,
    }
}

fn percent_encode_path_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn to_pct(vol: f64) -> u32 {
    (vol.clamp(0.0, 1.0) * 100.0).round() as u32
}
