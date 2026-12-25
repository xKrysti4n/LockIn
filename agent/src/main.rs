#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod config;
mod lcu;
mod mock;
mod push;
mod runes;
mod server;
mod state;
mod tray;
mod tray_ui;
mod tunnel;
mod updater;

use crate::catalog::{load_catalog, SkinCatalogCache};
use crate::config::{data_dir, detect_tailscale_https_url, load_or_create_config};
use crate::lcu::run_lcu_driver;
use crate::mock::run_mock_driver;
use crate::push::{spawn_push_watcher, PushManager};
use crate::runes::RuneEngine;
use crate::server::{build_router, PairingUrls, SharedServerState};
use crate::state::{AgentMode, AppState, CommandEnvelope};
use crate::tray::spawn_tray;
use crate::tunnel::start_quick_tunnel;
use crate::updater::UpdateManager;
use clap::Parser;
use qrcode::render::unicode;
use qrcode::QrCode;
use std::fs::OpenOptions;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot, watch};
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(
    name = "lockin-agent",
    version,
    about = "Ultra-lightweight League of Legends LCU bridge and mobile PWA server"
)]
struct Cli {
    /// Run in simulated mock mode (Lobby -> Queue -> ReadyCheck -> Ban -> Pick -> Finalize)
    #[arg(long)]
    mock: bool,

    /// Port to listen on for the mobile PWA and WebSocket bridge
    #[arg(long, default_value_t = 8742)]
    port: u16,

    /// Bind host address
    #[arg(long, default_value = "0.0.0.0")]
    host: String,

    /// Optional temporary pairing token override
    #[arg(long)]
    token: Option<String>,

    /// Rotate the persisted pairing token (invalidates previously paired devices)
    #[arg(long)]
    new_token: bool,

    /// Start a free, zero-config Cloudflare Quick Tunnel (auto-HTTPS for Android/iOS PWA & Push)
    #[arg(long)]
    tunnel: bool,

    /// Permanent hosted PWA URL (e.g. https://<user>.github.io/LockIn) to pair with --tunnel
    #[arg(long)]
    pwa_url: Option<String>,

    /// Public HTTPS base URL of this agent (e.g. Tailscale Serve or custom domain)
    #[arg(long)]
    public_url: Option<String>,

    /// Disable Windows System Tray icon (useful for headless/CI runs)
    #[arg(long)]
    no_tray: bool,

    /// Start minimized in the System Tray without popping open the panel
    #[arg(long)]
    silent: bool,

    /// Optional explicit path to the League of Legends lockfile
    #[arg(long)]
    lockfile: Option<PathBuf>,

    /// Optional override path to a PWA directory on disk (defaults to embedded single-binary PWA)
    #[arg(long)]
    web_dir: Option<PathBuf>,
}

fn attach_parent_console_if_cli() {
    #[cfg(windows)]
    {
        let wants_console = std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "-h" | "--help" | "-V" | "--version" | "--no-tray"
            )
        });
        if wants_console {
            unsafe {
                let _ = windows_sys::Win32::System::Console::AttachConsole(u32::MAX);
            }
        }
    }
}

fn init_logging(headless_console: bool) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("lockin_agent=info,tower_http=warn"));

    if headless_console {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(false)
            .init();
        return;
    }

    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let log_path = dir.join("lockin.log");
    if let Ok(file) = OpenOptions::new().create(true).write(true).truncate(true).open(&log_path) {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(false)
            .with_ansi(false)
            .with_writer(Mutex::new(file))
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(false)
            .init();
    }
}

fn detect_lan_ip() -> IpAddr {
    local_ip_address::local_ip().unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
}

fn build_pairing_urls(
    lan_ip: IpAddr,
    port: u16,
    token: &str,
    agent_https_base: Option<&str>,
    pwa_base: Option<&str>,
) -> PairingUrls {
    let lan_url = format!("http://{lan_ip}:{port}/?token={token}");
    let local_url = format!("http://127.0.0.1:{port}/?token={token}");

    let https_url = match (pwa_base, agent_https_base) {
        (Some(pwa), Some(agent)) => {
            let pwa_clean = pwa.trim_end_matches('/');
            let agent_clean = agent.trim_end_matches('/');
            Some(format!(
                "{pwa_clean}/?agent={}&token={token}",
                url_encode_component(agent_clean)
            ))
        }
        (None, Some(agent)) => {
            let agent_clean = agent.trim_end_matches('/');
            Some(format!("{agent_clean}/?token={token}"))
        }
        _ => None,
    };

    let primary_url = https_url.clone().unwrap_or_else(|| lan_url.clone());

    PairingUrls {
        primary_url,
        lan_url,
        https_url,
        local_url,
        port,
    }
}

fn url_encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn print_pairing_banner(urls: &PairingUrls, token: &str, mode: AgentMode, push_subs: usize) {
    println!();
    println!("========================================================");
    println!(
        "  LockIn Agent v{}  [{}]",
        env!("CARGO_PKG_VERSION"),
        match mode {
            AgentMode::Mock => "MOCK MODE",
            AgentMode::Live => "LIVE LCU",
        }
    );
    println!("========================================================");
    println!("  Scan this QR code on your phone:");
    println!();

    if let Ok(code) = QrCode::new(urls.primary_url.as_bytes()) {
        let rendered = code
            .render::<unicode::Dense1x2>()
            .dark_color(unicode::Dense1x2::Light)
            .light_color(unicode::Dense1x2::Dark)
            .quiet_zone(true)
            .build();
        for line in rendered.lines() {
            println!("  {line}");
        }
    }

    println!();
    if let Some(ref https) = urls.https_url {
        println!("  HTTPS PWA: {https}");
    }
    println!("  LAN URL:   {}", urls.lan_url);
    println!("  Local QR:  http://127.0.0.1:{}/pair", urls.port);
    println!("  Token:     {token}");
    println!("  Push Subs: {push_subs}");
    println!("========================================================");
    println!();
}

async fn notify_existing_instance(port: u16) -> bool {
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(2))
        .build()
    else {
        return false;
    };
    let url = format!("http://127.0.0.1:{port}/api/tray-action");
    client
        .post(url)
        .json(&serde_json::json!({ "action": "show" }))
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false)
}

#[tokio::main]
async fn main() {
    attach_parent_console_if_cli();
    let _ = rustls::crypto::ring::default_provider().install_default();

    let cli = Cli::parse();
    init_logging(cli.no_tray || cfg!(debug_assertions));

    let mode = if cli.mock {
        AgentMode::Mock
    } else {
        AgentMode::Live
    };

    let cfg = load_or_create_config(cli.token, cli.new_token, cli.public_url, cli.pwa_url);
    let token = cfg.token;

    let addr: SocketAddr = format!("{}:{}", cli.host, cli.port)
        .parse()
        .expect("Invalid host or port");
    let listener = match TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(err) => {
            // If LockIn is already running on this port, pop open its tray panel and exit cleanly!
            if notify_existing_instance(cli.port).await {
                info!("LockIn is already running on port {}; opened existing tray panel", cli.port);
                return;
            }
            panic!("Failed to bind {addr}: {err}");
        }
    };

    // Optional zero-config Cloudflare Quick Tunnel (--tunnel)
    let mut tunnel_handle = if cli.tunnel {
        match start_quick_tunnel(cli.port).await {
            Ok(handle) => Some(handle),
            Err(err) => {
                warn!("Could not start Cloudflare Quick Tunnel: {err}");
                None
            }
        }
    } else {
        None
    };

    let agent_https_base = tunnel_handle
        .as_ref()
        .map(|h| h.public_url.clone())
        .or(cfg.public_url)
        .or_else(|| detect_tailscale_https_url(cli.port));

    let lan_ip = detect_lan_ip();
    let urls = build_pairing_urls(
        lan_ip,
        cli.port,
        &token,
        agent_https_base.as_deref(),
        cfg.pwa_url.as_deref(),
    );

    let catalog = Arc::new(load_catalog().await);
    let rune_engine = RuneEngine::new(&catalog);
    let skin_cache = SkinCatalogCache::new(&catalog);
    let push = PushManager::load_or_create();
    let updater = UpdateManager::new();
    updater.spawn_background_checker();
    let all_champion_ids: Vec<i64> = catalog.champions.iter().map(|c| c.id).collect();

    let initial_state = AppState::initial(mode, catalog.version.clone());
    let (state_tx, state_rx) = watch::channel(initial_state);
    let (cmd_tx, cmd_rx) = mpsc::channel::<CommandEnvelope>(64);

    spawn_push_watcher(state_rx.clone(), push.clone());

    let driver_handle = match mode {
        AgentMode::Mock => {
            let ver = catalog.version.clone();
            let skins = skin_cache.clone();
            tokio::spawn(async move {
                run_mock_driver(ver, all_champion_ids, skins, state_tx, cmd_rx).await;
            })
        }
        AgentMode::Live => {
            let ver = catalog.version.clone();
            let lockfile = cli.lockfile.clone();
            let runes = rune_engine.clone();
            let skins = skin_cache.clone();
            tokio::spawn(async move {
                run_lcu_driver(ver, lockfile, runes, skins, state_tx, cmd_rx).await;
            })
        }
    };

    let push_subs = push.subscription_count().await;

    let (tray_shutdown_tx, tray_shutdown_rx) = oneshot::channel::<()>();
    let tray_tx = if !cli.no_tray {
        let tray_ui_url = format!("http://127.0.0.1:{}/tray-ui", cli.port);
        let pair_page_url = format!("http://127.0.0.1:{}/pair", cli.port);
        Some(spawn_tray(
            mode,
            tray_ui_url,
            pair_page_url,
            urls.local_url.clone(),
            !cli.silent,
            updater.clone(),
            tokio::runtime::Handle::current(),
            tray_shutdown_tx,
        ))
    } else {
        None
    };

    let shared = SharedServerState {
        token: token.clone(),
        mode,
        catalog,
        rune_engine,
        skin_cache,
        push,
        updater,
        urls: urls.clone(),
        tray_tx,
        state_rx,
        cmd_tx,
    };

    let router = build_router(shared, cli.web_dir);

    if cli.no_tray || cfg!(debug_assertions) {
        print_pairing_banner(&urls, &token, mode, push_subs);
    }
    info!(url = %urls.primary_url, "LockIn listening on http://{addr}");

    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal(tray_shutdown_rx))
    .await
    .expect("HTTP server error");

    if let Some(ref mut t) = tunnel_handle {
        t.stop().await;
    }
    driver_handle.abort();
    info!("LockIn agent shut down cleanly");
}

async fn shutdown_signal(tray_rx: oneshot::Receiver<()>) {
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received (Ctrl+C)");
        }
        _ = tray_rx => {
            info!("Shutdown signal received (System Tray)");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_github_pages_plus_tunnel_pairing_url() {
        let urls = build_pairing_urls(
            IpAddr::V4(Ipv4Addr::new(192, 168, 0, 105)),
            8742,
            "abc123",
            Some("https://rift-demo.trycloudflare.com"),
            Some("https://user.github.io/LockIn"),
        );
        assert_eq!(
            urls.primary_url,
            "https://user.github.io/LockIn/?agent=https%3A%2F%2Frift-demo.trycloudflare.com&token=abc123"
        );
    }
}
