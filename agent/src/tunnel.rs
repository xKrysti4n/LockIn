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

/// Start a zero-config public HTTPS + WebSocket (`wss://`) tunnel.
///
/// Strategy:
/// 1. `pinggy.io` via built-in `ssh.exe` on port 443 (fast ~2s, zero extra binary,
///    works through NAT/IPv6/WARP, and verified full `wss://` frame delivery).
/// 2. Fallback to `cloudflared` Quick Tunnel (`--edge-ip-version 4`).
pub async fn start_quick_tunnel(local_port: u16) -> Result<TunnelHandle, String> {
    match start_pinggy_tunnel(local_port).await {
        Ok(handle) => return Ok(handle),
        Err(err) => {
            warn!("pinggy.io tunnel unavailable ({err}); trying Cloudflare Quick Tunnel fallback...");
        }
    }

    start_cloudflare_tunnel(local_port).await
}

async fn start_pinggy_tunnel(local_port: u16) -> Result<TunnelHandle, String> {
    info!(
        port = local_port,
        "Starting pinggy.io HTTPS/WSS tunnel (via ssh:443)..."
    );

    let mut cmd = Command::new("ssh");
    cmd.args([
        "-p",
        "443",
        "-T",
        "-o",
        "StrictHostKeyChecking=no",
        "-o",
        if cfg!(windows) {
            "UserKnownHostsFile=NUL"
        } else {
            "UserKnownHostsFile=/dev/null"
        },
        "-o",
        "ServerAliveInterval=30",
        "-o",
        "ServerAliveCountMax=3",
        "-o",
        "ExitOnForwardFailure=yes",
        &format!("-R0:127.0.0.1:{local_port}"),
        "free.pinggy.io",
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .kill_on_drop(true);

    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to launch ssh: {e}"))?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Could not capture ssh stdout".to_string())?;
    let stderr = child.stderr.take();

    if let Some(err_stream) = stderr {
        tokio::spawn(async move {
            let mut lines = BufReader::new(err_stream).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                debug!(pinggy_stderr = %line);
            }
        });
    }

    let mut lines = BufReader::new(stdout).lines();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(18);
    let mut found_url: Option<String> = None;

    while tokio::time::Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        match tokio::time::timeout(remaining, lines.next_line()).await {
            Ok(Ok(Some(line))) => {
                debug!(pinggy = %line);
                if let Some(url) = extract_pinggy_url(&line) {
                    found_url = Some(url);
                    break;
                }
            }
            Ok(Ok(None)) => break,
            Ok(Err(err)) => {
                warn!("Error reading pinggy.io output: {err}");
                break;
            }
            Err(_) => break,
        }
    }

    let Some(public_url) = found_url else {
        let _ = child.kill().await;
        return Err("Timed out waiting for pinggy.io tunnel URL".into());
    };

    // Keep draining stdout so ssh never blocks on a full pipe
    tokio::spawn(async move {
        while let Ok(Some(_)) = lines.next_line().await {}
    });

    info!(url = %public_url, "pinggy.io HTTPS/WSS tunnel active");
    Ok(TunnelHandle { public_url, child })
}

async fn start_cloudflare_tunnel(local_port: u16) -> Result<TunnelHandle, String> {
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

    let bin_name = if cfg!(windows) {
        "cloudflared.exe"
    } else {
        "cloudflared"
    };
    let cached = data_dir().join("bin").join(bin_name);
    if cached.exists() {
        return Ok(cached);
    }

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
        Err("Please install `cloudflared` and ensure it is on your PATH".into())
    }
}

pub fn extract_pinggy_url(line: &str) -> Option<String> {
    let idx = line.find("https://")?;
    let rest = &line[idx..];
    let end = rest
        .find(|c: char| {
            c.is_whitespace()
                || c == '|'
                || c == '"'
                || c == '\''
                || c == ','
                || c == '\\'
                || c == '}'
                || c == ']'
        })
        .unwrap_or(rest.len());
    let candidate = rest[..end].trim_end_matches('/');
    if (candidate.contains(".pinggy-free.link")
        || candidate.contains(".free.pinggy.link")
        || candidate.contains(".free.pinggy.net")
        || candidate.contains(".pinggy.link"))
        && !candidate.contains("dashboard.pinggy")
    {
        Some(candidate.to_string())
    } else {
        None
    }
}

pub fn extract_trycloudflare_url(line: &str) -> Option<String> {
    let idx = line.find("https://")?;
    let rest = &line[idx..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '|' || c == '"' || c == '\'')
        .unwrap_or(rest.len());
    let candidate = rest[..end].trim_end_matches('/');
    if candidate.contains(".trycloudflare.com") && !candidate.contains("api.trycloudflare.com") {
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
        let line = "2026-12-25T18:00:00Z INF |  https://rift-mobile-test.trycloudflare.com   |";
        assert_eq!(
            extract_trycloudflare_url(line).as_deref(),
            Some("https://rift-mobile-test.trycloudflare.com")
        );
        assert_eq!(
            extract_trycloudflare_url("Requesting https://api.trycloudflare.com"),
            None
        );
    }

    #[test]
    fn extracts_pinggy_tunnel_url_and_skips_dashboard() {
        assert_eq!(
            extract_pinggy_url("Upgrade to Pinggy Pro: https://dashboard.pinggy.io"),
            None
        );
        assert_eq!(
            extract_pinggy_url("https://tefwh-2a09-bac5-506c-2969--420-29.run.pinggy-free.link"),
            Some("https://tefwh-2a09-bac5-506c-2969--420-29.run.pinggy-free.link".to_string())
        );
        assert_eq!(
            extract_pinggy_url("https://endnv-2a09-bac5.free.pinggy.net"),
            Some("https://endnv-2a09-bac5.free.pinggy.net".to_string())
        );
    }
}
