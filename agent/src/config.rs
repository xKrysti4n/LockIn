use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tracing::{debug, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistentConfig {
    pub token: String,
    #[serde(default)]
    pub public_url: Option<String>,
    #[serde(default)]
    pub pwa_url: Option<String>,
}

pub fn data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("LockIn");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config").join("lockin");
    }
    PathBuf::from(".lockin")
}

pub fn generate_token() -> String {
    let mut rng = rand::thread_rng();
    let bytes: [u8; 16] = rng.r#gen();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn load_or_create_config(
    explicit_token: Option<String>,
    rotate_token: bool,
    explicit_public_url: Option<String>,
    explicit_pwa_url: Option<String>,
) -> PersistentConfig {
    let dir = data_dir();
    let path = dir.join("config.json");

    let mut cfg = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<PersistentConfig>(s.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_else(|| PersistentConfig {
            token: generate_token(),
            public_url: None,
            pwa_url: None,
        });

    let mut dirty = !path.exists();

    if rotate_token {
        cfg.token = generate_token();
        dirty = true;
    }
    if let Some(tok) = explicit_token {
        if cfg.token != tok {
            cfg.token = tok;
            dirty = false;
        }
    }
    if let Some(url) = explicit_public_url {
        let cleaned = url.trim_end_matches('/').to_string();
        if !cleaned.is_empty() {
            cfg.public_url = Some(cleaned);
            dirty = true;
        }
    }
    if let Some(url) = explicit_pwa_url {
        let cleaned = url.trim_end_matches('/').to_string();
        if !cleaned.is_empty() {
            cfg.pwa_url = Some(cleaned);
            dirty = true;
        }
    }

    if dirty {
        if let Err(err) = save_json(&path, &cfg) {
            warn!("Could not persist config to {}: {err}", path.display());
        }
    }

    cfg
}

pub fn save_json<T: Serialize>(path: &PathBuf, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    fs::write(path, body).map_err(|e| e.to_string())
}

/// Attempts to detect an active Tailscale Serve HTTPS URL forwarding to `local_port`.
pub fn detect_tailscale_https_url(local_port: u16) -> Option<String> {
    let output = Command::new("tailscale")
        .args(["serve", "status", "--json"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let val: Value = serde_json::from_slice(&output.stdout).ok()?;
    let web = val.get("Web")?.as_object()?;
    let port_needle = format!(":{local_port}");

    for (host_port, entry) in web {
        let handlers = entry.get("Handlers").and_then(Value::as_object);
        let matches_port = handlers
            .map(|h| {
                h.values().any(|v| {
                    v.get("Proxy")
                        .and_then(Value::as_str)
                        .map(|p| p.contains(&port_needle))
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false);

        if matches_port {
            let clean_host = host_port.strip_suffix(":443").unwrap_or(host_port);
            let url = format!("https://{clean_host}");
            debug!(url = %url, "Detected active Tailscale Serve HTTPS endpoint");
            return Some(url);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_config_with_utf8_bom() {
        let raw = "\u{feff}{\"token\":\"0853c1ff716190a476982c47dc3b150c\",\"publicUrl\":null,\"pwaUrl\":\"https://xkrysti4n.github.io/LockIn\"}";
        let cfg: PersistentConfig =
            serde_json::from_str(raw.trim_start_matches('\u{feff}')).expect("BOM-stripped JSON");
        assert_eq!(cfg.token, "0853c1ff716190a476982c47dc3b150c");
        assert_eq!(
            cfg.pwa_url.as_deref(),
            Some("https://xkrysti4n.github.io/LockIn")
        );
    }
}
