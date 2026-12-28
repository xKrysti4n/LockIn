use crate::config::data_dir;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tracing::{debug, info, warn};

const CLOUDFLARED_WIN_URL: &str =
    "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-windows-amd64.exe";

pub struct TunnelHandle {
    pub public_url: String,
    child: Child,
}

impl TunnelHandle {
    pub async fn stop(&mut self) {
        let _ = self.child.kill().await;
    }
}

impl Drop for TunnelHandle {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}

pub async fn start_quick_tunnel(local_port: u16) -> Result<TunnelHandle, String> {
    let bin = ensure_cloudflared_binary().await?;
    info!(
        bin = %bin.display(),
        port = local_port,
        "Starting Cloudflare Quick Tunnel (zero-config HTTPS)..."
    );

    let mut cmd = Command::new(&bin);
    cmd.args([
        "tunnel",
        "--no-autoupdate",
        "--edge-ip-version",
        "4",
        "--url",
        &format!("http://127.0.0.1:{local_port}"),
    ])
    .stdout(Stdio::null())
    .stderr(Stdio::piped())
    .kill_on_drop(true);

    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW (0x08000000) so no stray console pops up
        cmd.creation_flags(0x0800_0000);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to start cloudflared: {e}"))?;

    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "Could not capture cloudflared stderr".to_string())?;

    let mut lines = BufReader::new(stderr).lines();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(25);
    let mut found_url: Option<String> = None;
    let mut registered = false;

    while tokio::time::Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        match tokio::time::timeout(remaining, lines.next_line()).await {
            Ok(Ok(Some(line))) => {
                debug!(cloudflared = %line);
                if found_url.is_none() {
                    if let Some(url) = extract_trycloudflare_url(&line) {
                        info!(url = %url, "Cloudflare Quick Tunnel URL assigned; waiting for edge registration...");
                        found_url = Some(url);
                    }
                }
                if line.contains("Registered tunnel connection") {
                    registered = true;
                    break;
                }
            }
            Ok(Ok(None)) => break,
            Ok(Err(err)) => {
                warn!("Error reading cloudflared output: {err}");
                break;
            }
            Err(_) => break,
        }
    }

    let Some(public_url) = found_url else {
        let _ = child.kill().await;
        return Err(
            "Timed out waiting for Cloudflare Quick Tunnel URL (check internet connection)".into(),
        );
    };

    if !registered {
        warn!(url = %public_url, "Proceeding with tunnel URL before registration confirmation");
    }

    // Keep draining stderr in the background so cloudflared never blocks on a full pipe
    tokio::spawn(async move {
        while let Ok(Some(line)) = lines.next_line().await {
            if line.contains("ERR ") {
                debug!(cloudflared = %line);
            }
        }
    });

    info!(url = %public_url, registered, "Cloudflare Quick Tunnel active");
    Ok(TunnelHandle { public_url, child })
}

async fn ensure_cloudflared_binary() -> Result<PathBuf, String> {
    // 1. Check if `cloudflared` is already installed on PATH
    if let Ok(status) = Command::new("cloudflared")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
    {
        if status.success() {
            return Ok(PathBuf::from("cloudflared"));
        }
    }

    // 2. Check cached binary under %APPDATA%\LockIn\bin\
    let bin_name = if cfg!(windows) {
        "cloudflared.exe"
    } else {
        "cloudflared"
    };
    let cached = data_dir().join("bin").join(bin_name);
    if cached.exists() {
        return Ok(cached);
    }

    // 3. Auto-download official cloudflared binary on Windows
    #[cfg(windows)]
    {
        info!("Downloading official cloudflared binary (one-time setup)...");
        if let Some(parent) = cached.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(90))
            .build()
            .map_err(|e| e.to_string())?;

        let resp = client
            .get(CLOUDFLARED_WIN_URL)
            .send()
            .await
            .map_err(|e| format!("Failed to download cloudflared: {e}"))?
            .error_for_status()
            .map_err(|e| format!("Failed to download cloudflared: {e}"))?;

        let bytes = resp
            .bytes()
            .await
            .map_err(|e| format!("Failed to read cloudflared download: {e}"))?;

        let tmp = cached.with_extension("exe.tmp");
        std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &cached).map_err(|e| e.to_string())?;
        info!(path = %cached.display(), "Downloaded cloudflared successfully");
        Ok(cached)
    }

    #[cfg(not(windows))]
    {
        Err("cloudflared not found on PATH; install cloudflared to use --tunnel".into())
    }
}

pub fn extract_trycloudflare_url(line: &str) -> Option<String> {
    let start = line.find("https://")?;
    let rest = &line[start..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '|' || c == '"' || c == '\'' || c == ')')
        .unwrap_or(rest.len());
    let candidate = rest[..end].trim_end_matches('/');
    if candidate.contains(".trycloudflare.com") {
        Some(candidate.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_quick_tunnel_url_from_stderr_box() {
        let line = "2026-12-25T18:00:00Z INF |  https://hextech-rift-queue.trycloudflare.com  |";
        assert_eq!(
            extract_trycloudflare_url(line).as_deref(),
            Some("https://hextech-rift-queue.trycloudflare.com")
        );
        assert_eq!(extract_trycloudflare_url("https://example.com"), None);
    }
}
