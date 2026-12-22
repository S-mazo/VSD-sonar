use serde::Deserialize;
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

    pub fn current_addr(&self) -> Option<&str> {
        self.sonar_addr.as_deref()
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

    pub async fn fetch_volumes(&mut self) -> Result<HashMap<String, ChannelVolume>, String> {
        let addr = match self.sonar_addr.clone() {
            Some(a) => a,
            None => self.discover_addr().await?,
        };

        match self.fetch_volumes_from(&addr).await {
            Ok(map) => Ok(map),
            Err(first_err) => {
                // Re-discover once in case SteelSeries GG restarted and changed port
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
}

fn to_pct(vol: f64) -> u32 {
    (vol.clamp(0.0, 1.0) * 100.0).round() as u32
}
