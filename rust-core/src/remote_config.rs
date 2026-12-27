use crate::session::api_client;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::RwLock;
use std::time::Duration;

pub const REMOTE_CONFIG_URL: &str =
    "https://raw.githubusercontent.com/alabereche/RustDrop/main/clients.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteClientOverride {
    pub key: String,
    #[serde(default)]
    pub client_version: Option<String>,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub order: Option<usize>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteConfig {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub clients: Vec<RemoteClientOverride>,
}

static OVERRIDES: Lazy<RwLock<HashMap<String, (usize, RemoteClientOverride)>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));
static LAST_UPDATED: Lazy<RwLock<String>> = Lazy::new(|| RwLock::new("built-in".to_string()));

pub fn load_cached(cache_path: &str) {
    if let Ok(text) = std::fs::read_to_string(cache_path) {
        if let Ok(cfg) = serde_json::from_str::<RemoteConfig>(&text) {
            apply_config(cfg);
        }
    }
}

pub fn apply_config(cfg: RemoteConfig) {
    let mut map = HashMap::new();
    for (idx, c) in cfg.clients.into_iter().enumerate() {
        let ord = c.order.unwrap_or(idx);
        map.insert(c.key.to_lowercase(), (ord, c));
    }
    if let Ok(mut guard) = OVERRIDES.write() {
        *guard = map;
    }
    if !cfg.updated_at.is_empty() {
        if let Ok(mut g) = LAST_UPDATED.write() {
            *g = cfg.updated_at;
        }
    }
}

pub fn get_override(key: &str) -> Option<(usize, RemoteClientOverride)> {
    OVERRIDES
        .read()
        .ok()
        .and_then(|m| m.get(&key.to_lowercase()).cloned())
}

pub fn current_config_label() -> String {
    LAST_UPDATED
        .read()
        .map(|s| s.clone())
        .unwrap_or_else(|_| "built-in".to_string())
}

pub async fn refresh_remote_config(cache_path: Option<&str>) -> Result<String, String> {
    let resp = api_client()
        .get(REMOTE_CONFIG_URL)
        .header("User-Agent", "RustDrop/1.2.0")
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }

    let text = resp.text().await.map_err(|e| e.to_string())?;
    let cfg: RemoteConfig = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let count = cfg.clients.len();
    let updated = if cfg.updated_at.is_empty() {
        "updated".to_string()
    } else {
        cfg.updated_at.clone()
    };

    apply_config(cfg);

    if let Some(path) = cache_path {
        if !path.is_empty() {
            let _ = std::fs::write(path, &text);
        }
    }

    Ok(format!("تم تحديث {count} عملاء ({updated})"))
}
