use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use wifi_core::model::{AutoProtectSettings, SpotMeasurement};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedData {
    #[serde(default)]
    pub spots: Vec<SpotMeasurement>,
    #[serde(default)]
    pub gateway_baselines: HashMap<String, String>,
    #[serde(default = "default_auto_protect")]
    pub auto_protect: AutoProtectSettings,
}

fn default_auto_protect() -> AutoProtectSettings {
    AutoProtectSettings {
        enabled: true,
        interval_secs: 15,
    }
}

impl Default for PersistedData {
    fn default() -> Self {
        Self {
            spots: Vec::new(),
            gateway_baselines: HashMap::new(),
            auto_protect: default_auto_protect(),
        }
    }
}

pub fn data_file_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("WifiPulse").join("state.json")
}

pub fn load_persisted() -> PersistedData {
    let path = data_file_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return PersistedData::default();
    };
    serde_json::from_str::<PersistedData>(&raw).unwrap_or_default()
}

pub fn save_persisted(data: &PersistedData) {
    let path = data_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = fs::write(path, json);
    }
}
