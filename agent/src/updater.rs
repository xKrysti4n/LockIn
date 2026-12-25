use crate::tray::TraySignal;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{info, warn};

const REPO: &str = "xKrysti4n/LockIn";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    /// "idle" | "checking" | "up_to_date" | "available" | "downloading" | "verifying" | "restarting" | "error"
    pub status: String,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub download_url: Option<String>,
    pub sha_url: Option<String>,
    pub release_url: Option<String>,
    pub message: Option<String>,
}

impl UpdateInfo {
    fn initial() -> Self {
        Self {
            status: "idle".into(),
            current_version: CURRENT_VERSION.into(),
            latest_version: None,
            download_url: None,
            sha_url: None,
            release_url: Some(format!("https://github.com/{REPO}/releases/latest")),
            message: None,
        }
    }
}

#[derive(Clone)]
pub struct UpdateManager {
    state: Arc<RwLock<UpdateInfo>>,
    http: reqwest::Client,
}

impl UpdateManager {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .user_agent(format!("LockIn-Agent/{CURRENT_VERSION}"))
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Self {
            state: Arc::new(RwLock::new(UpdateInfo::initial())),
            http,
        }
    }

    pub async fn snapshot(&self) -> UpdateInfo {
        self.state.read().await.clone()
    }

    /// Background check 4s after startup and every 6 hours thereafter.
    pub fn spawn_background_checker(&self) {
        let mgr = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(4)).await;
            let _ = mgr.check_now().await;

            let mut interval = tokio::time::interval(Duration::from_secs(6 * 3600));
            interval.tick().await; // skip immediate tick
            loop {
                interval.tick().await;
                let cur = mgr.snapshot().await;
                if matches!(cur.status.as_str(), "downloading" | "verifying" | "restarting") {
                    continue;
                }
                let _ = mgr.check_now().await;
            }
        });
    }

    pub async fn check_now(&self) -> UpdateInfo {
        {
            let mut s = self.state.write().await;
            if matches!(s.status.as_str(), "downloading" | "verifying" | "restarting") {
                return s.clone();
            }
            s.status = "checking".into();
            s.message = Some("Checking GitHub Releases...".into());
        }

        let api_url = format!("https://api.github.com/repos/{REPO}/releases/latest");
        let resp = match self.http.get(&api_url).send().await {
            Ok(r) => r,
            Err(err) => {
                warn!("Update check failed: {err}");
                let mut s = self.state.write().await;
                s.status = "error".into();
                s.message = Some("Could not reach GitHub".into());
                return s.clone();
            }
        };

        if !resp.status().is_success() {
            let code = resp.status();
            let mut s = self.state.write().await;
            s.status = "error".into();
            s.message = Some(format!("GitHub returned HTTP {code}"));
            return s.clone();
        }

        let json: Value = match resp.json().await {
            Ok(v) => v,
            Err(err) => {
                let mut s = self.state.write().await;
                s.status = "error".into();
                s.message = Some(format!("Invalid release metadata: {err}"));
                return s.clone();
            }
        };

        let tag = json
            .get("tag_name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let latest = strip_v(tag).to_string();
        if latest.is_empty() {
            let mut s = self.state.write().await;
            s.status = "error".into();
            s.message = Some("Release tag missing".into());
            return s.clone();
        }

        let release_url = json
            .get("html_url")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| Some(format!("https://github.com/{REPO}/releases/tag/{tag}")));

        let mut download_url: Option<String> = None;
        let mut sha_url: Option<String> = None;
        if let Some(assets) = json.get("assets").and_then(Value::as_array) {
            for asset in assets {
                let name = asset.get("name").and_then(Value::as_str).unwrap_or("");
                let url = asset
                    .get("browser_download_url")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                if name == "lockin-agent.exe" {
                    download_url = url;
                } else if name == "lockin-agent.exe.sha256" {
                    sha_url = url;
                }
            }
        }

        let newer = is_newer_version(CURRENT_VERSION, &latest);
        let mut s = self.state.write().await;
        s.latest_version = Some(latest.clone());
        s.release_url = release_url;
        s.download_url = download_url;
        s.sha_url = sha_url;

        if newer {
            if s.download_url.is_some() {
                s.status = "available".into();
                s.message = Some(format!("v{latest} is ready to install"));
                info!(current = CURRENT_VERSION, latest = %latest, "New LockIn update available");
            } else {
                // Release tag exists, but Windows binary is still being built by GitHub Actions
                s.status = "up_to_date".into();
                s.message = Some(format!("v{latest} is building on GitHub Actions..."));
            }
        } else {
            s.status = "up_to_date".into();
            s.message = Some(format!("Up to date (v{CURRENT_VERSION})"));
        }

        s.clone()
    }

    /// Download latest binary, verify SHA-256, swap executable on exit, and relaunch.
    pub fn spawn_install(&self, tray_tx: Option<Sender<TraySignal>>) {
        let mgr = self.clone();
        tokio::spawn(async move {
            if let Err(err) = mgr.install_inner(tray_tx).await {
                warn!("Self-update failed: {err}");
                let mut s = mgr.state.write().await;
                s.status = "error".into();
                s.message = Some(err);
            }
        });
    }

    async fn install_inner(&self, tray_tx: Option<Sender<TraySignal>>) -> Result<(), String> {
        // Guard against concurrent installs
        {
            let s = self.state.read().await;
            if matches!(s.status.as_str(), "downloading" | "verifying" | "restarting") {
                return Ok(());
            }
        }

        let mut info = self.snapshot().await;
        if info.download_url.is_none() || info.status != "available" {
            info = self.check_now().await;
        }
        if info.status != "available" {
            return Ok(());
        }

        let download_url = info
            .download_url
            .clone()
            .ok_or_else(|| "Download URL not available yet".to_string())?;
        let target_version = info.latest_version.clone().unwrap_or_else(|| "latest".into());

        let current_exe =
            std::env::current_exe().map_err(|e| format!("Cannot locate current exe: {e}"))?;
        let staged_exe = current_exe.with_extension("exe.new");

        // 1. Download new binary
        {
            let mut s = self.state.write().await;
            s.status = "downloading".into();
            s.message = Some(format!("Downloading v{target_version}..."));
        }

        let dl_client = reqwest::Client::builder()
            .user_agent(format!("LockIn-Agent/{CURRENT_VERSION}"))
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|e| e.to_string())?;

        let resp = dl_client
            .get(&download_url)
            .send()
            .await
            .map_err(|e| format!("Download failed: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Download failed (HTTP {})", resp.status()));
        }
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| format!("Download interrupted: {e}"))?;
        if bytes.len() < 100_000 {
            return Err("Downloaded file is unexpectedly small".into());
        }

        tokio::fs::write(&staged_exe, &bytes)
            .await
            .map_err(|e| format!("Failed to write staged update: {e}"))?;

        // 2. Verify SHA-256 if published
        if let Some(ref sha_url) = info.sha_url {
            {
                let mut s = self.state.write().await;
                s.status = "verifying".into();
                s.message = Some("Verifying SHA-256 checksum...".into());
            }
            if let Ok(sha_resp) = dl_client.get(sha_url).send().await {
                if sha_resp.status().is_success() {
                    if let Ok(sha_text) = sha_resp.text().await {
                        if let Some(expected) = parse_sha256_file(&sha_text) {
                            let actual = sha256_hex(&bytes);
                            if !expected.eq_ignore_ascii_case(&actual) {
                                let _ = std::fs::remove_file(&staged_exe);
                                return Err("SHA-256 checksum mismatch!".into());
                            }
                            info!(version = %target_version, "Update SHA-256 verified");
                        }
                    }
                }
            }
        }

        // 3. Launch detached Windows replacement script & exit cleanly
        {
            let mut s = self.state.write().await;
            s.status = "restarting".into();
            s.message = Some(format!("Restarting into v{target_version}..."));
        }

        spawn_swap_and_relaunch(&current_exe, &staged_exe, &target_version)?;

        // Give the tray UI a brief moment to paint "Restarting..."
        tokio::time::sleep(Duration::from_millis(350)).await;

        if let Some(tx) = tray_tx {
            let _ = tx.send(TraySignal::Quit);
            tokio::time::sleep(Duration::from_millis(800)).await;
        }
        std::process::exit(0);
    }
}

fn strip_v(raw: &str) -> &str {
    raw.trim().trim_start_matches(['v', 'V'])
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = strip_v(raw).split('-').next()?;
    let mut parts = clean.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(c), Some(n)) => n > c,
        _ => false,
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn parse_sha256_file(contents: &str) -> Option<String> {
    let token = contents.split_whitespace().next()?;
    if token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(token.to_ascii_lowercase())
    } else {
        None
    }
}

#[cfg(windows)]
fn spawn_swap_and_relaunch(
    current_exe: &Path,
    staged_exe: &Path,
    new_version: &str,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let pid = std::process::id();
    let esc = |s: &str| s.replace('\'', "''");
    let cur_str = esc(&current_exe.to_string_lossy());
    let new_str = esc(&staged_exe.to_string_lossy());
    let ver_str = esc(new_version);

    // Preserve original CLI arguments (excluding argv[0])
    let args: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| a != "--update")
        .collect();
    let args_expr = if args.is_empty() {
        String::new()
    } else {
        let list = args
            .iter()
            .map(|a| format!("'{}'", esc(a)))
            .collect::<Vec<_>>()
            .join(", ");
        format!(" -ArgumentList @({list})")
    };

    let ps = format!(
        "$p = {pid}; \
         for ($i = 0; $i -lt 40; $i++) {{ if (-not (Get-Process -Id $p -ErrorAction SilentlyContinue)) {{ break }}; Start-Sleep -Milliseconds 250 }}; \
         for ($j = 0; $j -lt 15; $j++) {{ try {{ Move-Item -LiteralPath '{new_str}' -Destination '{cur_str}' -Force; break }} catch {{ Start-Sleep -Milliseconds 250 }} }}; \
         $k = 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\LockIn'; \
         if (Test-Path $k) {{ Set-ItemProperty -Path $k -Name 'DisplayVersion' -Value '{ver_str}' -ErrorAction SilentlyContinue }}; \
         Start-Process -FilePath '{cur_str}'{args_expr}"
    );

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to spawn updater helper: {e}"))?;

    Ok(())
}

#[cfg(not(windows))]
fn spawn_swap_and_relaunch(
    _current_exe: &Path,
    _staged_exe: &Path,
    _new_version: &str,
) -> Result<(), String> {
    Err("Self-update is only supported on Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(is_newer_version("0.7.0", "0.8.0"));
        assert!(is_newer_version("0.7.0", "v0.7.1"));
        assert!(is_newer_version("0.9.9", "0.10.0"));
        assert!(is_newer_version("0.8.0", "1.0.0"));
        assert!(!is_newer_version("0.8.0", "0.8.0"));
        assert!(!is_newer_version("0.8.0", "v0.8.0"));
        assert!(!is_newer_version("0.8.1", "0.8.0"));
    }

    #[test]
    fn hashes_and_parses_sha256() {
        let hex = sha256_hex(b"lockin");
        assert_eq!(hex.len(), 64);
        let parsed = parse_sha256_file(&format!("{hex}  lockin-agent.exe\n"));
        assert_eq!(parsed.as_deref(), Some(hex.as_str()));
        assert_eq!(parse_sha256_file("not-a-hash"), None);
    }
}
