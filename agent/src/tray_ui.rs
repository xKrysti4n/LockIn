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

/// Localhost-only JSON live status endpoint polled by the Riot Vanguard-style tray flyout.
pub async fn handle_tray_status(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<SharedServerState>,
) -> Response {
    if !addr.ip().is_loopback() {
        return StatusCode::FORBIDDEN.into_response();
    }

    let app = state.state_rx.borrow().clone();
    let push_subs = state.push.subscription_count().await;
    let phase_label = match &app.phase {
        GamePhase::None => "BEZCZYNNY",
        GamePhase::Lobby => "LOBBY",
        GamePhase::Matchmaking => "W KOLEJCE",
        GamePhase::ReadyCheck => "READY CHECK",
        GamePhase::ChampSelect => "CHAMP SELECT",
        GamePhase::InProgress => "W GRZE",
        GamePhase::EndOfGame => "PO MECZU",
        GamePhase::Other(_) => "AKTYWNY",
    };

    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "mode": match state.mode {
            AgentMode::Mock => "MOCK",
            AgentMode::Live => "LIVE",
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
        _ => {
            return (StatusCode::BAD_REQUEST, Json(json!({ "ok": false }))).into_response();
        }
    }

    Json(json!({ "ok": true })).into_response()
}

/// Renders the Riot Vanguard-inspired dark floating tray panel (localhost-only).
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
                .min_dimensions(164, 164)
                .dark_color(svg::Color("#0c0e13"))
                .light_color(svg::Color("#ffffff"))
                .quiet_zone(true)
                .build()
        })
        .unwrap_or_default();

    let mode_tag = match state.mode {
        AgentMode::Mock => "MOCK",
        AgentMode::Live => "LIVE",
    };

    let html = format!(
        r##"<!doctype html>
<html lang="pl">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>LockIn</title>
<style>
  * {{ box-sizing: border-box; user-select: none; -webkit-user-select: none; }}
  html, body {{
    margin: 0;
    padding: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: #0e0f12;
    color: #f3f4f6;
    font-family: 'Segoe UI Variable', 'Segoe UI', Inter, system-ui, sans-serif;
    -webkit-font-smoothing: antialiased;
  }}
  .shell {{
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: #0e0f12;
    border: 1px solid #22252e;
    border-radius: 10px;
    overflow: hidden;
  }}
  /* Top Header — exact Riot Vanguard dark minimalist bar */
  .topbar {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 13px 14px 12px;
    border-bottom: 1px solid #1b1d24;
    background: #0b0c0f;
  }}
  .brand {{
    display: flex;
    align-items: center;
    gap: 9px;
  }}
  .brand-title {{
    font-size: 12px;
    font-weight: 800;
    letter-spacing: 0.16em;
    color: #f0e6d2;
    text-transform: uppercase;
  }}
  .mode-pill {{
    font-size: 9px;
    font-weight: 800;
    letter-spacing: 0.1em;
    padding: 2px 6px;
    border-radius: 4px;
    background: rgba(10, 200, 185, 0.14);
    color: #2dd4bf;
  }}
  .top-actions {{
    display: flex;
    align-items: center;
    gap: 4px;
  }}
  .icon-btn {{
    width: 28px;
    height: 28px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: #8b91a0;
    cursor: pointer;
    transition: background 120ms, color 120ms;
  }}
  .icon-btn:hover {{
    background: #1b1e27;
    color: #f3f4f6;
  }}
  .content {{
    flex: 1;
    overflow-y: auto;
    padding: 14px 14px 12px;
    display: flex;
    flex-direction: column;
    gap: 13px;
  }}
  .section-label {{
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.12em;
    color: #6b7280;
    text-transform: uppercase;
    margin: 0 0 7px 2px;
  }}
  .cards {{
    display: flex;
    flex-direction: column;
    gap: 6px;
  }}
  /* Riot Vanguard signature card with vertical left accent bar */
  .card {{
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 12px 10px 14px;
    background: #15171d;
    border: 1px solid #20232c;
    border-radius: 8px;
    overflow: hidden;
  }}
  .card::before {{
    content: '';
    position: absolute;
    left: 0;
    top: 7px;
    bottom: 7px;
    width: 3px;
    border-radius: 0 3px 3px 0;
    background: #4b5563;
  }}
  .card.ok::before {{ background: #14d8a5; }}
  .card.gold::before {{ background: #c8aa6e; }}
  .card.muted::before {{ background: #4b5563; }}
  .card-left {{
    display: flex;
    flex-direction: column;
    min-width: 0;
  }}
  .card-title {{
    font-size: 12.5px;
    font-weight: 600;
    color: #f3f4f6;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .card-sub {{
    font-size: 10.5px;
    color: #7b8293;
    margin-top: 1px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .card-status {{
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    flex-shrink: 0;
    margin-left: 10px;
  }}
  .st-ok {{ color: #14d8a5; }}
  .st-gold {{ color: #d4b572; }}
  .st-muted {{ color: #6b7280; }}
  /* QR Pairing Card */
  .qr-card {{
    display: flex;
    align-items: center;
    gap: 13px;
    padding: 11px;
    background: #15171d;
    border: 1px solid #20232c;
    border-radius: 10px;
  }}
  .qr-box {{
    flex-shrink: 0;
    background: #ffffff;
    padding: 6px;
    border-radius: 8px;
    line-height: 0;
  }}
  .qr-box svg {{
    width: 116px;
    height: 116px;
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
    font-size: 12.5px;
    font-weight: 700;
    color: #f0e6d2;
  }}
  .qr-desc {{
    font-size: 11px;
    line-height: 1.4;
    color: #8b91a0;
  }}
  .copy-btn {{
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 7px 10px;
    border-radius: 7px;
    border: 1px solid rgba(200, 170, 110, 0.35);
    background: rgba(200, 170, 110, 0.12);
    color: #f0e6d2;
    font-size: 11px;
    font-weight: 700;
    cursor: pointer;
    transition: background 120ms, transform 80ms;
  }}
  .copy-btn:hover {{ background: rgba(200, 170, 110, 0.22); }}
  .copy-btn:active {{ transform: scale(0.97); }}
  /* Meta & Footer */
  .meta-row {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 11px;
    color: #6b7280;
    padding: 0 2px;
  }}
  .link-btn {{
    border: 0;
    background: transparent;
    color: #8b91a0;
    font-size: 11px;
    cursor: pointer;
    padding: 2px 4px;
    border-radius: 4px;
  }}
  .link-btn:hover {{ color: #f3f4f6; background: #1a1d25; }}
  .footer {{
    padding: 10px 14px 14px;
    border-top: 1px solid #1b1d24;
    background: #0b0c0f;
    display: flex;
    gap: 8px;
  }}
  .primary-btn {{
    flex: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 38px;
    border-radius: 8px;
    border: 1px solid #262a35;
    background: #161922;
    color: #f3f4f6;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    transition: background 120ms, border-color 120ms;
  }}
  .primary-btn:hover {{
    background: #1d212d;
    border-color: rgba(20, 216, 165, 0.45);
  }}
  .quit-btn {{
    width: 38px;
    height: 38px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 8px;
    border: 1px solid #2a1d21;
    background: #191215;
    color: #f87171;
    cursor: pointer;
    transition: background 120ms;
  }}
  .quit-btn:hover {{ background: #2c151b; }}
</style>
</head>
<body>
  <div class="shell">
    <div class="topbar">
      <div class="brand">
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none">
          <path d="M12 2.5L20 7.2V16.8L12 21.5L4 16.8V7.2L12 2.5Z" stroke="#c8aa6e" stroke-width="1.9" stroke-linejoin="round" fill="#131722"/>
          <path d="M8.5 12.2L11 14.7L15.8 9.6" stroke="#14d8a5" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
        <span class="brand-title">LOCKIN</span>
        <span class="mode-pill">{mode_tag}</span>
      </div>
      <div class="top-actions">
        <button class="icon-btn" title="Otwórz logi" onclick="trayAction('open_logs')">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/></svg>
        </button>
        <button class="icon-btn" title="Ukryj do zasobnika" onclick="trayAction('hide')">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
        </button>
      </div>
    </div>

    <div class="content">
      <div>
        <div class="section-label">STAN USŁUGI</div>
        <div class="cards">
          <div id="card-lcu" class="card gold">
            <div class="card-left">
              <div class="card-title">League of Legends (LCU)</div>
              <div id="sub-lcu" class="card-sub">Szukanie klienta gry...</div>
            </div>
            <span id="st-lcu" class="card-status st-gold">OCZEKUJE</span>
          </div>

          <div id="card-tunnel" class="card muted">
            <div class="card-left">
              <div class="card-title">Połączenie HTTPS / PWA</div>
              <div id="sub-tunnel" class="card-sub">Sprawdzanie...</div>
            </div>
            <span id="st-tunnel" class="card-status st-muted">LAN</span>
          </div>

          <div id="card-phase" class="card ok">
            <div class="card-left">
              <div class="card-title">Status gry</div>
              <div id="sub-phase" class="card-sub">Synchronizacja na żywo</div>
            </div>
            <span id="st-phase" class="card-status st-ok">GOTOWY</span>
          </div>

          <div id="card-push" class="card muted">
            <div class="card-left">
              <div class="card-title">Powiadomienia Push</div>
              <div id="sub-push" class="card-sub">Zablokowany ekran (Android/iOS)</div>
            </div>
            <span id="st-push" class="card-status st-muted">0 URZĄDZEŃ</span>
          </div>
        </div>
      </div>

      <div>
        <div class="section-label">PAROWANIE TELEFONU</div>
        <div class="qr-card">
          <div class="qr-box">{qr_svg}</div>
          <div class="qr-info">
            <div class="qr-heading">Zeskanuj aparatem</div>
            <div class="qr-desc">Otwórz link na telefonie i kliknij <strong>Zainstaluj PWA</strong>.</div>
            <button id="copy-btn" class="copy-btn" onclick="copyPrimaryUrl()">
              Kopiuj link parowania
            </button>
          </div>
        </div>
      </div>

      <div class="meta-row">
        <span>LockIn v{ver}</span>
        <button id="autostart-btn" class="link-btn" onclick="toggleAutostart()">Autostart: —</button>
      </div>
    </div>

    <div class="footer">
      <button class="primary-btn" onclick="trayAction('open_browser')">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none">
          <path d="M12 2.5L20 7.2V16.8L12 21.5L4 16.8V7.2L12 2.5Z" stroke="#14d8a5" stroke-width="2" stroke-linejoin="round"/>
          <path d="M8.5 12.2L11 14.7L15.8 9.6" stroke="#14d8a5" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
        Otwórz podgląd aplikacji
      </button>
      <button class="quit-btn" title="Zakończ LockIn" onclick="trayAction('quit')">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M18.36 6.64a9 9 0 1 1-12.73 0"/><line x1="12" y1="2" x2="12" y2="12"/></svg>
      </button>
    </div>
  </div>

<script>
  let primaryUrl = {primary_url_json};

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
    el.textContent = on ? 'Autostart: Włączony ✓' : 'Autostart: Wyłączony';
    el.style.color = on ? '#14d8a5' : '#8b91a0';
  }}

  async function copyPrimaryUrl() {{
    const btn = document.getElementById('copy-btn');
    try {{
      await navigator.clipboard.writeText(primaryUrl);
      btn.textContent = 'Skopiowano ✓';
      setTimeout(() => (btn.textContent = 'Kopiuj link parowania'), 1800);
    }} catch {{
      btn.textContent = 'Błąd kopiowania';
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
        stLcu.textContent = 'DZIAŁA';
        subLcu.textContent = s.summonerName || 'Klient LoL podłączony';
      }} else {{
        cardLcu.className = 'card gold';
        stLcu.className = 'card-status st-gold';
        stLcu.textContent = 'OCZEKUJE';
        subLcu.textContent = 'Uruchom League of Legends';
      }}

      const cardTun = document.getElementById('card-tunnel');
      const stTun = document.getElementById('st-tunnel');
      const subTun = document.getElementById('sub-tunnel');
      if (s.hasHttps) {{
        cardTun.className = 'card ok';
        stTun.className = 'card-status st-ok';
        stTun.textContent = 'HTTPS';
        subTun.textContent = 'Cloudflare / Tailscale aktywny';
      }} else {{
        cardTun.className = 'card gold';
        stTun.className = 'card-status st-gold';
        stTun.textContent = 'LAN';
        subTun.textContent = 'Sieć lokalna Wi-Fi';
      }}

      const stPhase = document.getElementById('st-phase');
      stPhase.textContent = s.phase;

      const cardPush = document.getElementById('card-push');
      const stPush = document.getElementById('st-push');
      if (s.pushSubscriptions > 0) {{
        cardPush.className = 'card ok';
        stPush.className = 'card-status st-ok';
        stPush.textContent = 'AKTYWNE (' + s.pushSubscriptions + ')';
      }} else {{
        cardPush.className = 'card muted';
        stPush.className = 'card-status st-muted';
        stPush.textContent = 'BRAK';
      }}

      updateAutostartLabel(s.autostart);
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
