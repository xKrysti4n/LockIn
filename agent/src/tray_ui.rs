use crate::server::SharedServerState;
use crate::state::{AgentMode, GamePhase};
use crate::tray::{is_autostart_enabled, open_data_dir, open_in_browser, open_logs, set_autostart, TraySignal};
use axum::extract::{ConnectInfo, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::Json;
use qrcode::render::svg;
use qrcode::QrCode;
use serde::Deserialize;
use serde_json::json;
use std::net::SocketAddr;

#[derive(Deserialize)]
pub struct TrayActionBody {
    pub action: String,
}

/// Localhost-only JSON live status endpoint polled by the floating tray panel.
pub async fn handle_tray_status(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<SharedServerState>,
) -> Response {
    if !addr.ip().is_loopback() {
        return StatusCode::FORBIDDEN.into_response();
    }

    let app = state.state_rx.borrow().clone();
    let push_subs = state.push.subscription_count().await;
    let update_info = state.updater.snapshot().await;
    let phase_label = match &app.phase {
        GamePhase::None => "IDLE",
        GamePhase::Lobby => "LOBBY",
        GamePhase::Matchmaking => "IN_QUEUE",
        GamePhase::ReadyCheck => "READY_CHECK",
        GamePhase::ChampSelect => "CHAMP_SELECT",
        GamePhase::InProgress => "IN_GAME",
        GamePhase::EndOfGame => "POST_GAME",
        GamePhase::Other(_) => "ACTIVE",
    };

    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "mode": match state.mode {
            AgentMode::Mock => "mock",
            AgentMode::Live => "live",
        },
        "lcuConnected": app.lcu_connected,
        "summonerName": app.summoner_name,
        "phase": phase_label,
        "hasHttps": state.urls.https_url.is_some(),
        "primaryUrl": state.urls.primary_url,
        "lanUrl": state.urls.lan_url,
        "localUrl": state.urls.local_url,
        "pushSubscriptions": push_subs,
        "autostart": is_autostart_enabled(),
        "update": update_info,
    }))
    .into_response()
}

/// Localhost-only control actions invoked by buttons inside the tray popup (or second instance).
pub async fn handle_tray_action(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<SharedServerState>,
    Json(body): Json<TrayActionBody>,
) -> Response {
    if !addr.ip().is_loopback() {
        return StatusCode::FORBIDDEN.into_response();
    }

    match body.action.as_str() {
        "show" => {
            if let Some(ref tx) = state.tray_tx {
                let _ = tx.send(TraySignal::Show);
            }
        }
        "hide" => {
            if let Some(ref tx) = state.tray_tx {
                let _ = tx.send(TraySignal::Hide);
            }
        }
        "quit" => {
            if let Some(ref tx) = state.tray_tx {
                let _ = tx.send(TraySignal::Quit);
            }
        }
        "toggle_autostart" => {
            let next = !is_autostart_enabled();
            let _ = set_autostart(next);
            return Json(json!({ "ok": true, "autostart": is_autostart_enabled() })).into_response();
        }
        "open_browser" => {
            open_in_browser(&state.urls.local_url);
        }
        "open_logs" => {
            open_logs();
        }
        "open_data" => {
            open_data_dir();
        }
        "check_update" => {
            let info = state.updater.check_now().await;
            return Json(json!({ "ok": true, "update": info })).into_response();
        }
        "install_update" => {
            state.updater.spawn_install(state.tray_tx.clone());
            return Json(json!({ "ok": true })).into_response();
        }
        _ => {
            return (StatusCode::BAD_REQUEST, Json(json!({ "ok": false }))).into_response();
        }
    }

    Json(json!({ "ok": true })).into_response()
}

/// Renders the floating tray flyout in OpenCode / AnomalyCo default aesthetic (with Hextech toggle).
pub async fn handle_tray_ui(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<SharedServerState>,
) -> Response {
    if !addr.ip().is_loopback() {
        return (StatusCode::FORBIDDEN, "Localhost only").into_response();
    }

    let qr_svg = QrCode::new(state.urls.primary_url.as_bytes())
        .map(|code| {
            code.render::<svg::Color>()
                .min_dimensions(156, 156)
                .dark_color(svg::Color("#0a0a0a"))
                .light_color(svg::Color("#ffffff"))
                .quiet_zone(true)
                .build()
        })
        .unwrap_or_default();

    let mode_tag = match state.mode {
        AgentMode::Mock => "Mock",
        AgentMode::Live => "Live",
    };

    let html = format!(
        r##"<!doctype html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>LockIn</title>
<style>
  :root, [data-theme='dark'] {{
    --bg: #0c0c0c;
    --bar: #0c0c0c;
    --surface: #161616;
    --surface-hover: #242424;
    --border: #2e2e2e;
    --border-strong: #4b4b4b;
    --fg: #aeaeae;
    --fg-bright: #fafafa;
    --fg-muted: #8f8f8f;
    --fg-dim: #6a6a6a;
    --accent: #fafafa;
    --accent-fg: #0c0c0c;
    --ok: #54d483;
    --info: #fafafa;
    --warn: #f4b434;
    --danger: #ed5a5a;
    --radius: 4px;
    --font: 'Inter', 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
    --mono: 'JetBrains Mono', 'Cascadia Mono', Consolas, ui-monospace, monospace;
  }}
  [data-theme='light'] {{
    --bg: #fbfbfb;
    --bar: #fbfbfb;
    --surface: #ffffff;
    --surface-hover: #eeeeee;
    --border: #e0e0e0;
    --border-strong: #c8c8c8;
    --fg: #5c5c5c;
    --fg-bright: #161616;
    --fg-muted: #6b6b6b;
    --fg-dim: #888888;
    --accent: #161616;
    --accent-fg: #ffffff;
    --ok: #239f50;
    --info: #161616;
    --warn: #eb980a;
    --danger: #db2424;
    --radius: 4px;
    --font: 'Inter', 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif;
    --mono: 'JetBrains Mono', 'Cascadia Mono', Consolas, ui-monospace, monospace;
  }}
  * {{ box-sizing: border-box; user-select: none; -webkit-user-select: none; }}
  html, body {{
    margin: 0;
    padding: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--bg);
    color: var(--fg);
    font-family: var(--font);
    -webkit-font-smoothing: antialiased;
  }}
  .shell {{
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden;
  }}
  .topbar {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 11px 14px;
    border-bottom: 1px solid var(--border);
    background: var(--bar);
  }}
  .brand {{
    display: flex;
    align-items: center;
    gap: 8px;
  }}
  .glyph {{
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }}
  .brand-title {{
    font-family: var(--mono);
    font-size: 13px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: var(--fg-bright);
  }}
  .mode-pill {{
    font-family: var(--mono);
    font-size: 10px;
    font-weight: 500;
    padding: 1px 6px;
    border-radius: 3px;
    border: 1px solid var(--border);
    color: var(--fg-muted);
  }}
  .top-actions {{
    display: flex;
    align-items: center;
    gap: 4px;
  }}
  .icon-btn {{
    height: 26px;
    min-width: 26px;
    padding: 0 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 1px solid transparent;
    border-radius: var(--radius);
    background: transparent;
    color: var(--fg-muted);
    font-family: var(--font);
    font-size: 10px;
    font-weight: 700;
    cursor: pointer;
    transition: background 120ms, color 120ms, border-color 120ms;
  }}
  .icon-btn:hover {{
    background: var(--surface-hover);
    border-color: var(--border);
    color: var(--fg-bright);
  }}
  .content {{
    flex: 1;
    overflow-y: auto;
    scrollbar-width: none;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 11px;
  }}
  .content::-webkit-scrollbar {{ display: none; }}
  .section-label {{
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.1em;
    color: var(--fg-dim);
    text-transform: uppercase;
    margin: 0 0 6px 1px;
  }}
  .cards {{
    display: flex;
    flex-direction: column;
    gap: 6px;
  }}
  .card {{
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 9px 11px 9px 13px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }}
  .card::before {{
    content: '';
    position: absolute;
    left: 0;
    top: 6px;
    bottom: 6px;
    width: 3px;
    background: var(--fg-dim);
  }}
  .card.ok::before {{ background: var(--ok); }}
  .card.warn::before {{ background: var(--accent); }}
  .card.info::before {{ background: var(--info); }}
  .card-left {{
    display: flex;
    flex-direction: column;
    min-width: 0;
  }}
  .card-title {{
    font-size: 12px;
    font-weight: 600;
    color: var(--fg-bright);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .card-sub {{
    font-size: 10px;
    color: var(--fg-muted);
    margin-top: 2px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .card-status {{
    font-size: 10.5px;
    font-weight: 800;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    flex-shrink: 0;
    margin-left: 8px;
  }}
  .st-ok {{ color: var(--ok); }}
  .st-warn {{ color: var(--accent); }}
  .st-info {{ color: var(--info); }}
  .st-muted {{ color: var(--fg-dim); }}
  .qr-card {{
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }}
  .qr-box {{
    flex-shrink: 0;
    background: #ffffff;
    padding: 5px;
    border-radius: var(--radius);
    line-height: 0;
  }}
  .qr-box svg {{
    width: 112px;
    height: 112px;
    display: block;
  }}
  .qr-info {{
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }}
  .qr-heading {{
    font-size: 12px;
    font-weight: 700;
    color: var(--fg-bright);
  }}
  .qr-desc {{
    font-size: 10.5px;
    line-height: 1.4;
    color: var(--fg-muted);
  }}
  .copy-btn {{
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 7px 9px;
    border-radius: var(--radius);
    border: 1px solid var(--accent);
    background: transparent;
    color: var(--accent);
    font-family: var(--font);
    font-size: 10.5px;
    font-weight: 700;
    cursor: pointer;
    transition: background 120ms, color 120ms;
  }}
  .copy-btn:hover {{ background: var(--accent); color: #0a0a0a; }}
  .meta-row {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 10.5px;
    color: var(--fg-dim);
    padding: 0 1px;
  }}
  .link-btn {{
    border: 0;
    background: transparent;
    color: var(--fg-muted);
    font-family: var(--font);
    font-size: 10.5px;
    cursor: pointer;
    padding: 2px 4px;
    border-radius: var(--radius);
  }}
  .link-btn:hover {{ color: var(--fg-bright); background: var(--surface-hover); }}
  .update-banner {{
    display: none;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 9px 11px;
    border: 1px solid var(--accent);
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--accent) 10%, var(--surface));
  }}
  .update-banner.visible {{ display: flex; }}
  .update-text {{
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }}
  .update-title {{
    font-size: 11.5px;
    font-weight: 700;
    color: var(--fg-bright);
  }}
  .update-sub {{
    font-size: 10px;
    color: var(--fg-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .update-cta {{
    flex-shrink: 0;
    padding: 6px 10px;
    border-radius: var(--radius);
    border: 1px solid var(--accent);
    background: var(--accent);
    color: #0a0a0a;
    font-family: var(--font);
    font-size: 10.5px;
    font-weight: 800;
    cursor: pointer;
    transition: opacity 120ms;
  }}
  .update-cta:hover {{ opacity: 0.88; }}
  .update-cta:disabled {{ opacity: 0.55; cursor: default; }}
  .footer {{
    padding: 10px 13px 13px;
    border-top: 1px solid var(--border);
    background: var(--bar);
    display: flex;
    gap: 8px;
  }}
  .primary-btn {{
    flex: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 36px;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--fg-bright);
    font-family: var(--font);
    font-size: 11.5px;
    font-weight: 700;
    cursor: pointer;
    transition: background 120ms, border-color 120ms;
  }}
  .primary-btn:hover {{
    background: var(--surface-hover);
    border-color: var(--accent);
  }}
  .quit-btn {{
    width: 36px;
    height: 36px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--danger);
    cursor: pointer;
    transition: background 120ms, border-color 120ms;
  }}
  .quit-btn:hover {{ border-color: var(--danger); background: #221215; }}
</style>
</head>
<body>
  <div class="shell">
    <div class="topbar">
      <div class="brand">
        <span class="glyph">
          <svg width="14" height="17" viewBox="0 0 16 20" fill="none">
            <rect x="1" y="1" width="14" height="18" stroke="var(--fg-bright)" stroke-width="1.6"/>
            <rect x="4.5" y="6.5" width="7" height="7" fill="var(--fg-bright)"/>
          </svg>
        </span>
        <span class="brand-title">lockin</span>
        <span class="mode-pill">{mode_tag}</span>
      </div>
      <div class="top-actions">
        <button id="theme-btn" class="icon-btn" title="Switch theme (Dark / Light)" onclick="toggleTheme()">Dark</button>
        <button class="icon-btn" title="Open logs" onclick="trayAction('open_logs')">Logs</button>
        <button class="icon-btn" title="Hide to tray" onclick="trayAction('hide')">✕</button>
      </div>
    </div>

    <div class="content">
      <div id="update-banner" class="update-banner">
        <div class="update-text">
          <div id="update-title" class="update-title">Update available</div>
          <div id="update-sub" class="update-sub">New version ready</div>
        </div>
        <button id="update-cta" class="update-cta" onclick="installUpdate()">Update</button>
      </div>

      <div>
        <div class="section-label">System Status</div>
        <div class="cards">
          <div id="card-lcu" class="card warn">
            <div class="card-left">
              <div class="card-title">League Client (LCU)</div>
              <div id="sub-lcu" class="card-sub">Scanning LeagueClientUx.exe...</div>
            </div>
            <span id="st-lcu" class="card-status st-warn">WAITING</span>
          </div>

          <div id="card-tunnel" class="card info">
            <div class="card-left">
              <div class="card-title">HTTPS Tunnel / PWA</div>
              <div id="sub-tunnel" class="card-sub">Checking...</div>
            </div>
            <span id="st-tunnel" class="card-status st-info">LAN</span>
          </div>

          <div id="card-phase" class="card ok">
            <div class="card-left">
              <div class="card-title">Game Phase</div>
              <div id="sub-phase" class="card-sub">Live WebSocket sync</div>
            </div>
            <span id="st-phase" class="card-status st-ok">READY</span>
          </div>

          <div id="card-push" class="card">
            <div class="card-left">
              <div class="card-title">Web Push (VAPID)</div>
              <div id="sub-push" class="card-sub">Locked-screen alerts</div>
            </div>
            <span id="st-push" class="card-status st-muted">0 SUBS</span>
          </div>
        </div>
      </div>

      <div>
        <div class="section-label">Phone Pairing</div>
        <div class="qr-card">
          <div class="qr-box">{qr_svg}</div>
          <div class="qr-info">
            <div class="qr-heading">Scan QR on phone</div>
            <div class="qr-desc">Open link on Android or iOS and tap <strong>Install</strong>.</div>
            <button id="copy-btn" class="copy-btn" onclick="copyPrimaryUrl()">
              Copy Pairing URL
            </button>
          </div>
        </div>
      </div>

      <div class="meta-row">
        <span>LockIn v{ver}</span>
        <button id="update-check-btn" class="link-btn" onclick="checkUpdate()">Check updates</button>
        <button id="autostart-btn" class="link-btn" onclick="toggleAutostart()">Autostart</button>
      </div>
    </div>

    <div class="footer">
      <button class="primary-btn" onclick="trayAction('open_browser')">
        Open App Preview
      </button>
      <button class="quit-btn" title="Quit LockIn" onclick="trayAction('quit')">⏻</button>
    </div>
  </div>

<script>
  let primaryUrl = {primary_url_json};

  function applyTheme(t) {{
    if (t !== 'light' && t !== 'dark') t = 'dark';
    document.documentElement.setAttribute('data-theme', t);
    localStorage.setItem('lockin_theme', t);
    const btn = document.getElementById('theme-btn');
    if (btn) btn.textContent = t === 'light' ? 'Light' : 'Dark';
  }}

  function toggleTheme() {{
    const cur = document.documentElement.getAttribute('data-theme') || 'dark';
    applyTheme(cur === 'dark' ? 'light' : 'dark');
  }}

  applyTheme(localStorage.getItem('lockin_theme') || 'dark');

  async function trayAction(action) {{
    try {{
      await fetch('/api/tray-action', {{
        method: 'POST',
        headers: {{ 'Content-Type': 'application/json' }},
        body: JSON.stringify({{ action }})
      }});
    }} catch {{}}
  }}

  async function toggleAutostart() {{
    try {{
      const r = await fetch('/api/tray-action', {{
        method: 'POST',
        headers: {{ 'Content-Type': 'application/json' }},
        body: JSON.stringify({{ action: 'toggle_autostart' }})
      }});
      const d = await r.json();
      updateAutostartLabel(d.autostart);
    }} catch {{}}
  }}

  function updateAutostartLabel(on) {{
    const el = document.getElementById('autostart-btn');
    el.textContent = on ? 'autostart: [on]' : 'autostart: [off]';
    el.style.color = on ? 'var(--ok)' : 'var(--fg-muted)';
  }}

  async function copyPrimaryUrl() {{
    const btn = document.getElementById('copy-btn');
    try {{
      await navigator.clipboard.writeText(primaryUrl);
      btn.textContent = 'Copied [ok]';
      setTimeout(() => (btn.textContent = 'Copy Pairing URL'), 1800);
    }} catch {{
      btn.textContent = 'Copy failed';
    }}
  }}

  async function checkUpdate() {{
    const btn = document.getElementById('update-check-btn');
    if (btn) btn.textContent = 'checking...';
    try {{
      const r = await fetch('/api/tray-action', {{
        method: 'POST',
        headers: {{ 'Content-Type': 'application/json' }},
        body: JSON.stringify({{ action: 'check_update' }})
      }});
      const d = await r.json();
      if (d && d.update) renderUpdate(d.update);
    }} catch {{
      if (btn) btn.textContent = 'check_failed';
    }}
  }}

  async function installUpdate() {{
    const cta = document.getElementById('update-cta');
    if (cta) {{ cta.disabled = true; cta.textContent = 'Starting...'; }}
    try {{
      await fetch('/api/tray-action', {{
        method: 'POST',
        headers: {{ 'Content-Type': 'application/json' }},
        body: JSON.stringify({{ action: 'install_update' }})
      }});
    }} catch {{}}
  }}

  function renderUpdate(u) {{
    if (!u) return;
    const banner = document.getElementById('update-banner');
    const title = document.getElementById('update-title');
    const sub = document.getElementById('update-sub');
    const cta = document.getElementById('update-cta');
    const chk = document.getElementById('update-check-btn');

    const showBanner = ['available', 'downloading', 'verifying', 'restarting'].includes(u.status);
    banner.className = showBanner ? 'update-banner visible' : 'update-banner';

    if (u.status === 'available') {{
      title.textContent = 'Update v' + (u.latestVersion || 'new');
      sub.textContent = u.message || 'Ready to install';
      cta.disabled = false;
      cta.textContent = 'Update Now';
      chk.textContent = 'v' + (u.latestVersion || 'new') + '!';
      chk.style.color = 'var(--accent)';
    }} else if (u.status === 'downloading') {{
      title.textContent = 'Updating...';
      sub.textContent = u.message || 'Downloading release...';
      cta.disabled = true;
      cta.textContent = 'Downloading';
      chk.textContent = 'updating...';
      chk.style.color = 'var(--accent)';
    }} else if (u.status === 'verifying') {{
      title.textContent = 'Verifying...';
      sub.textContent = 'Checking SHA-256 hash';
      cta.disabled = true;
      cta.textContent = 'Verifying';
    }} else if (u.status === 'restarting') {{
      title.textContent = 'Restarting LockIn';
      sub.textContent = u.message || 'Applying update...';
      cta.disabled = true;
      cta.textContent = 'Restarting';
    }} else if (u.status === 'checking') {{
      chk.textContent = 'checking...';
      chk.style.color = 'var(--fg-muted)';
    }} else if (u.status === 'up_to_date') {{
      chk.textContent = 'up_to_date';
      chk.style.color = 'var(--ok)';
    }} else if (u.status === 'error') {{
      chk.textContent = 'update_err';
      chk.title = u.message || 'Update check failed';
      chk.style.color = 'var(--danger)';
    }} else {{
      chk.textContent = 'check_update';
      chk.style.color = 'var(--fg-muted)';
    }}
  }}

  async function refreshStatus() {{
    try {{
      const res = await fetch('/api/tray-status');
      if (!res.ok) return;
      const s = await res.json();
      primaryUrl = s.primaryUrl || primaryUrl;

      const cardLcu = document.getElementById('card-lcu');
      const stLcu = document.getElementById('st-lcu');
      const subLcu = document.getElementById('sub-lcu');
      if (s.lcuConnected) {{
        cardLcu.className = 'card ok';
        stLcu.className = 'card-status st-ok';
        stLcu.textContent = 'ONLINE';
        subLcu.textContent = s.summonerName || 'LCU attached';
      }} else {{
        cardLcu.className = 'card warn';
        stLcu.className = 'card-status st-warn';
        stLcu.textContent = 'WAITING';
        subLcu.textContent = 'Start League of Legends';
      }}

      const cardTun = document.getElementById('card-tunnel');
      const stTun = document.getElementById('st-tunnel');
      const subTun = document.getElementById('sub-tunnel');
      if (s.hasHttps) {{
        cardTun.className = 'card ok';
        stTun.className = 'card-status st-ok';
        stTun.textContent = 'HTTPS';
        subTun.textContent = 'Cloudflare / Tailscale active';
      }} else {{
        cardTun.className = 'card info';
        stTun.className = 'card-status st-info';
        stTun.textContent = 'LAN';
        subTun.textContent = 'Local Wi-Fi mode';
      }}

      document.getElementById('st-phase').textContent = s.phase;

      const cardPush = document.getElementById('card-push');
      const stPush = document.getElementById('st-push');
      if (s.pushSubscriptions > 0) {{
        cardPush.className = 'card ok';
        stPush.className = 'card-status st-ok';
        stPush.textContent = 'ACTIVE (' + s.pushSubscriptions + ')';
      }} else {{
        cardPush.className = 'card';
        stPush.className = 'card-status st-muted';
        stPush.textContent = '0 SUBS';
      }}

      updateAutostartLabel(s.autostart);
      renderUpdate(s.update);
    }} catch {{}}
  }}

  refreshStatus();
  setInterval(refreshStatus, 1500);
</script>
</body>
</html>"##,
        ver = env!("CARGO_PKG_VERSION"),
        primary_url_json = serde_json::to_string(&state.urls.primary_url).unwrap_or_else(|_| "\"\"".into()),
    );

    Html(html).into_response()
}
