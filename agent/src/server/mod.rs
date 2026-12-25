use crate::catalog::SkinCatalogCache;
use crate::push::{PushManager, PushNotificationPayload, PushSubscription};
use crate::runes::RuneEngine;
use crate::state::{
    now_epoch_ms, AgentMode, AppState, CatalogData, ClientCommand, CommandEnvelope, ServerMessage,
};
use crate::tray::TraySignal;
use crate::tray_ui::{handle_tray_action, handle_tray_status, handle_tray_ui};
use crate::updater::UpdateManager;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, Query, State};
use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use qrcode::render::svg;
use qrcode::QrCode;
use rust_embed::RustEmbed;
use serde::Deserialize;
use serde_json::json;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot, watch};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tracing::{debug, info, warn};

#[derive(RustEmbed)]
#[folder = "../web/dist"]
struct EmbeddedWeb;

#[derive(Clone)]
pub struct PairingUrls {
    pub primary_url: String,
    pub lan_url: String,
    pub https_url: Option<String>,
    pub local_url: String,
    pub port: u16,
}

#[derive(Clone)]
pub struct SharedServerState {
    pub token: String,
    pub mode: AgentMode,
    pub catalog: Arc<CatalogData>,
    pub rune_engine: RuneEngine,
    pub skin_cache: SkinCatalogCache,
    pub push: PushManager,
    pub updater: UpdateManager,
    pub urls: PairingUrls,
    pub tray_tx: Option<std::sync::mpsc::Sender<TraySignal>>,
    pub state_rx: watch::Receiver<AppState>,
    pub cmd_tx: mpsc::Sender<CommandEnvelope>,
}

#[derive(Deserialize)]
struct TokenQuery {
    token: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RunesQuery {
    champion_id: i64,
    role: Option<String>,
    token: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkinsQuery {
    champion_id: i64,
    token: Option<String>,
}

#[derive(Deserialize)]
struct UnsubscribeBody {
    endpoint: String,
}

fn is_authorized(expected: &str, query_token: Option<&str>, headers: &HeaderMap) -> bool {
    if let Some(q) = query_token {
        if constant_time_eq(expected.as_bytes(), q.as_bytes()) {
            return true;
        }
    }
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        if let Some(bearer) = auth.strip_prefix("Bearer ") {
            if constant_time_eq(expected.as_bytes(), bearer.as_bytes()) {
                return true;
            }
        }
    }
    false
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn build_router(state: SharedServerState, explicit_web_dir: Option<PathBuf>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let api_router = Router::new()
        .route("/pair", get(handle_pair_page))
        .route("/tray-ui", get(handle_tray_ui))
        .route("/api/tray-status", get(handle_tray_status))
        .route("/api/tray-action", post(handle_tray_action))
        .route("/api/health", get(handle_health))
        .route("/api/catalog", get(handle_catalog))
        .route("/api/runes", get(handle_runes))
        .route("/api/skins", get(handle_skins))
        .route("/api/push/vapid-key", get(handle_vapid_key))
        .route("/api/push/subscribe", post(handle_push_subscribe))
        .route("/api/push/unsubscribe", post(handle_push_unsubscribe))
        .route("/api/push/test", post(handle_push_test))
        .route("/ws", get(handle_ws_upgrade))
        .with_state(state);

    let router = if let Some(dir) = explicit_web_dir.filter(|d| d.join("index.html").exists()) {
        info!(path = %dir.display(), "Serving PWA from explicit --web-dir");
        let index_path = dir.join("index.html");
        let serve = ServeDir::new(dir).not_found_service(ServeFile::new(index_path));
        api_router.fallback_service(serve)
    } else if EmbeddedWeb::get("index.html").is_some() {
        info!("Serving embedded single-binary PWA (rust-embed)");
        api_router.fallback(get(handle_embedded_asset))
    } else {
        warn!("Embedded PWA not found; serving placeholder page");
        api_router.fallback(get(handle_missing_web))
    };

    router.layer(cors)
}

async fn handle_embedded_asset(uri: Uri) -> Response {
    let raw_path = uri.path().trim_start_matches('/');
    let path = if raw_path.is_empty() {
        "index.html"
    } else {
        raw_path
    };

    let (asset, resolved_path) = match EmbeddedWeb::get(path) {
        Some(file) => (file, path),
        None => match EmbeddedWeb::get("index.html") {
            Some(index) => (index, "index.html"),
            None => return StatusCode::NOT_FOUND.into_response(),
        },
    };

    let content_type = match resolved_path {
        p if p.ends_with(".webmanifest") => "application/manifest+json; charset=utf-8".to_string(),
        p if p.ends_with(".js") || p.ends_with(".mjs") => {
            "application/javascript; charset=utf-8".to_string()
        }
        p if p.ends_with(".css") => "text/css; charset=utf-8".to_string(),
        p if p.ends_with(".html") => "text/html; charset=utf-8".to_string(),
        p if p.ends_with(".png") => "image/png".to_string(),
        p if p.ends_with(".svg") => "image/svg+xml".to_string(),
        p => mime_guess::from_path(p).first_or_octet_stream().to_string(),
    };
    let cache_control = if resolved_path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };

    let mut headers = HeaderMap::new();
    if let Ok(v) = header::HeaderValue::from_str(&content_type) {
        headers.insert(header::CONTENT_TYPE, v);
    }
    if let Ok(v) = header::HeaderValue::from_str(cache_control) {
        headers.insert(header::CACHE_CONTROL, v);
    }
    if resolved_path == "sw.js" {
        headers.insert(
            header::HeaderName::from_static("service-worker-allowed"),
            header::HeaderValue::from_static("/"),
        );
    }

    (headers, asset.data.into_owned()).into_response()
}

/// Localhost-only desktop QR pairing page (opened from the Windows System Tray).
async fn handle_pair_page(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<SharedServerState>,
) -> Response {
    if !addr.ip().is_loopback() {
        return (
            StatusCode::FORBIDDEN,
            "Pairing page is only accessible from localhost (this PC).",
        )
            .into_response();
    }

    let primary_url = &state.urls.primary_url;
    let qr_svg = QrCode::new(primary_url.as_bytes())
        .map(|code| {
            code.render::<svg::Color>()
                .min_dimensions(240, 240)
                .dark_color(svg::Color("#090b10"))
                .light_color(svg::Color("#ffffff"))
                .quiet_zone(true)
                .build()
        })
        .unwrap_or_default();

    let mode_badge = match state.mode {
        AgentMode::Mock => "MOCK MODE",
        AgentMode::Live => "LIVE LCU",
    };
    let subs = state.push.subscription_count().await;
    let https_block = match &state.urls.https_url {
        Some(url) => format!(
            r#"<div class="row"><span class="lbl">HTTPS (Push Ready)</span><code>{url}</code></div>"#
        ),
        None => r#"<div class="hint"><strong>Want zero-config HTTPS PWA &amp; Locked-Screen Push?</strong><br>Run <code>lockin-agent.exe --tunnel</code> (auto Cloudflare Quick Tunnel — no account needed!) or <code>tailscale serve --bg 8742</code>.</div>"#.to_string(),
    };

    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>LockIn — Pair Phone</title>
<style>
  *{{box-sizing:border-box}}
  body{{margin:0;min-height:100vh;display:grid;place-items:center;padding:24px;background:#090b10;color:#f1f5f9;font-family:Inter,system-ui,-apple-system,sans-serif}}
  .card{{width:100%;max-width:460px;background:#111520;border:1px solid rgba(200,170,110,.3);border-radius:24px;padding:28px;box-shadow:0 24px 60px rgba(0,0,0,.6)}}
  .top{{display:flex;align-items:center;justify-content:space-between;margin-bottom:18px}}
  h1{{margin:0;font-size:20px;color:#f0e6d2}}
  .badge{{font-size:11px;font-weight:800;letter-spacing:.1em;padding:4px 10px;border-radius:999px;background:rgba(10,200,185,.15);color:#6ceee3}}
  .qr{{display:flex;justify-content:center;background:#fff;padding:14px;border-radius:18px;margin:16px 0}}
  .qr svg{{display:block;width:240px;height:240px}}
  .row{{margin-top:12px}}
  .lbl{{display:block;font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.08em;color:#94a3b8;margin-bottom:4px}}
  code{{display:block;word-break:break-all;background:#090b10;border:1px solid rgba(255,255,255,.08);padding:10px 12px;border-radius:12px;font-size:12px;color:#f0e6d2}}
  .actions{{display:flex;gap:10px;margin-top:16px}}
  button,a.btn{{flex:1;text-align:center;text-decoration:none;border:0;cursor:pointer;padding:12px;border-radius:12px;font-weight:800;font-size:13px}}
  button.primary{{background:linear-gradient(90deg,#c8aa6e,#a98648);color:#090b10}}
  a.secondary{{background:#1a2234;color:#e2e8f0;border:1px solid rgba(255,255,255,.1)}}
  .hint{{margin-top:16px;padding:12px 14px;border-radius:14px;background:rgba(10,200,185,.08);border:1px solid rgba(10,200,185,.25);font-size:12px;line-height:1.5;color:#cbd5e1}}
  .hint code{{display:inline;padding:2px 6px;border-radius:6px}}
  .meta{{margin-top:14px;font-size:12px;color:#64748b;text-align:center}}
</style>
</head>
<body>
<div class="card">
  <div class="top">
    <h1>LockIn Pairing</h1>
    <span class="badge">{mode_badge}</span>
  </div>
  <div class="qr">{qr_svg}</div>
  <div class="row"><span class="lbl">Primary Scan URL</span><code id="url">{primary_url}</code></div>
  <div class="row"><span class="lbl">LAN URL</span><code>{lan_url}</code></div>
  {https_block}
  <div class="actions">
    <button class="primary" onclick="navigator.clipboard.writeText(document.getElementById('url').textContent);this.textContent='Copied!'">Copy URL</button>
    <a class="btn secondary" href="{local_url}">Open Locally</a>
  </div>
  <div class="meta">Active Push Subscriptions: {subs} · Agent v{ver}</div>
</div>
</body>
</html>"#,
        lan_url = state.urls.lan_url,
        local_url = state.urls.local_url,
        ver = env!("CARGO_PKG_VERSION"),
    );

    Html(html).into_response()
}

async fn handle_health(State(state): State<SharedServerState>) -> impl IntoResponse {
    let push_subs = state.push.subscription_count().await;
    Json(json!({
        "ok": true,
        "mode": state.mode,
        "version": env!("CARGO_PKG_VERSION"),
        "ddragonVersion": state.catalog.version,
        "httpsUrl": state.urls.https_url,
        "pushSubscriptions": push_subs,
    }))
}

async fn handle_catalog(
    State(state): State<SharedServerState>,
    Query(query): Query<TokenQuery>,
    headers: HeaderMap,
) -> Response {
    if !is_authorized(&state.token, query.token.as_deref(), &headers) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid or missing pairing token" })),
        )
            .into_response();
    }
    Json((*state.catalog).clone()).into_response()
}

async fn handle_runes(
    State(state): State<SharedServerState>,
    Query(query): Query<RunesQuery>,
    headers: HeaderMap,
) -> Response {
    if !is_authorized(&state.token, query.token.as_deref(), &headers) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid or missing pairing token" })),
        )
            .into_response();
    }
    let role = query.role.as_deref().unwrap_or("middle");
    let response = state.rune_engine.get_builds(query.champion_id, role).await;
    Json(response).into_response()
}

async fn handle_skins(
    State(state): State<SharedServerState>,
    Query(query): Query<SkinsQuery>,
    headers: HeaderMap,
) -> Response {
    if !is_authorized(&state.token, query.token.as_deref(), &headers) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid or missing pairing token" })),
        )
            .into_response();
    }
    let skins = state
        .skin_cache
        .get_skins_for_champion(query.champion_id)
        .await;
    Json(json!({ "championId": query.champion_id, "skins": skins })).into_response()
}

async fn handle_vapid_key(
    State(state): State<SharedServerState>,
    Query(query): Query<TokenQuery>,
    headers: HeaderMap,
) -> Response {
    if !is_authorized(&state.token, query.token.as_deref(), &headers) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid or missing pairing token" })),
        )
            .into_response();
    }
    Json(json!({
        "publicKey": state.push.public_key_b64(),
        "subscriptions": state.push.subscription_count().await,
    }))
    .into_response()
}

async fn handle_push_subscribe(
    State(state): State<SharedServerState>,
    Query(query): Query<TokenQuery>,
    headers: HeaderMap,
    Json(sub): Json<PushSubscription>,
) -> Response {
    if !is_authorized(&state.token, query.token.as_deref(), &headers) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid or missing pairing token" })),
        )
            .into_response();
    }
    match state.push.subscribe(sub).await {
        Ok(count) => Json(json!({ "ok": true, "subscriptions": count })).into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, Json(json!({ "error": err }))).into_response(),
    }
}

async fn handle_push_unsubscribe(
    State(state): State<SharedServerState>,
    Query(query): Query<TokenQuery>,
    headers: HeaderMap,
    Json(body): Json<UnsubscribeBody>,
) -> Response {
    if !is_authorized(&state.token, query.token.as_deref(), &headers) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid or missing pairing token" })),
        )
            .into_response();
    }
    let count = state.push.unsubscribe(&body.endpoint).await;
    Json(json!({ "ok": true, "subscriptions": count })).into_response()
}

async fn handle_push_test(
    State(state): State<SharedServerState>,
    Query(query): Query<TokenQuery>,
    headers: HeaderMap,
) -> Response {
    if !is_authorized(&state.token, query.token.as_deref(), &headers) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid or missing pairing token" })),
        )
            .into_response();
    }
    let report = state
        .push
        .send_to_all(&PushNotificationPayload {
            title: "LockIn Test Notification".into(),
            body: "Web Push is working! Ready Check alerts will wake your phone.".into(),
            tag: "lockin-test".into(),
            url: "/".into(),
            kind: "test".into(),
        })
        .await;
    Json(report).into_response()
}

async fn handle_ws_upgrade(
    ws: WebSocketUpgrade,
    State(state): State<SharedServerState>,
    Query(query): Query<TokenQuery>,
    headers: HeaderMap,
) -> Response {
    if !is_authorized(&state.token, query.token.as_deref(), &headers) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid or missing pairing token" })),
        )
            .into_response();
    }
    ws.on_upgrade(move |socket| handle_ws_connection(socket, state))
}

async fn handle_ws_connection(socket: WebSocket, state: SharedServerState) {
    info!("Mobile PWA WebSocket client connected");
    let (mut ws_tx, mut ws_rx) = socket.split();
    let mut state_rx = state.state_rx.clone();

    let initial = state_rx.borrow_and_update().clone();
    if let Ok(json_str) = serde_json::to_string(&ServerMessage::State { payload: initial }) {
        if ws_tx.send(Message::Text(json_str.into())).await.is_err() {
            return;
        }
    }

    let (out_tx, mut out_rx) = mpsc::channel::<ServerMessage>(32);

    let writer = tokio::spawn(async move {
        while let Some(msg) = out_rx.recv().await {
            if let Ok(json_str) = serde_json::to_string(&msg) {
                if ws_tx.send(Message::Text(json_str.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    let state_out = out_tx.clone();
    let state_pusher = tokio::spawn(async move {
        while state_rx.changed().await.is_ok() {
            let latest = state_rx.borrow_and_update().clone();
            if state_out
                .send(ServerMessage::State { payload: latest })
                .await
                .is_err()
            {
                break;
            }
        }
    });

    while let Some(incoming) = ws_rx.next().await {
        match incoming {
            Ok(Message::Text(text)) => match serde_json::from_str::<ClientCommand>(&text) {
                Ok(ClientCommand::Ping) => {
                    let _ = out_tx
                        .send(ServerMessage::Pong {
                            server_time_ms: now_epoch_ms(),
                        })
                        .await;
                }
                Ok(cmd) => {
                    let request_id = cmd.request_id();
                    let (reply_tx, reply_rx) = oneshot::channel();
                    if state
                        .cmd_tx
                        .send(CommandEnvelope {
                            command: cmd,
                            reply: reply_tx,
                        })
                        .await
                        .is_err()
                    {
                        let _ = out_tx
                            .send(ServerMessage::Ack {
                                request_id,
                                ok: false,
                                error: Some("Agent backend is unavailable".into()),
                            })
                            .await;
                        continue;
                    }

                    let ack = match reply_rx.await {
                        Ok(Ok(())) => ServerMessage::Ack {
                            request_id,
                            ok: true,
                            error: None,
                        },
                        Ok(Err(err)) => ServerMessage::Ack {
                            request_id,
                            ok: false,
                            error: Some(err),
                        },
                        Err(_) => ServerMessage::Ack {
                            request_id,
                            ok: false,
                            error: Some("Command timed out".into()),
                        },
                    };
                    let _ = out_tx.send(ack).await;
                }
                Err(err) => {
                    debug!("Invalid WebSocket command JSON: {err}");
                    let _ = out_tx
                        .send(ServerMessage::Error {
                            message: format!("Invalid command: {err}"),
                        })
                        .await;
                }
            },
            Ok(Message::Close(_)) => break,
            Ok(Message::Ping(_)) | Ok(Message::Pong(_)) | Ok(Message::Binary(_)) => {}
            Err(err) => {
                debug!("WebSocket client error: {err}");
                break;
            }
        }
    }

    state_pusher.abort();
    drop(out_tx);
    let _ = writer.await;
    info!("Mobile PWA WebSocket client disconnected");
}

async fn handle_missing_web() -> Html<&'static str> {
    Html(
        r#"<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>LockIn Agent</title>
<style>body{background:#090b10;color:#e5e7eb;font-family:system-ui,sans-serif;display:grid;place-items:center;min-height:100vh;margin:0;padding:24px}main{max-width:440px;background:#111520;border:1px solid #262e42;border-radius:16px;padding:24px}code{background:#1c2333;padding:2px 6px;border-radius:6px;color:#d4b572}</style>
</head>
<body><main>
<h1>LockIn Agent Running</h1>
<p>The Rust agent API &amp; WebSocket server is live, but the built PWA (<code>web/dist</code>) was not embedded.</p>
<p>Run <code>bun install &amp;&amp; bun run build</code> inside <code>web/</code>, then rebuild the agent.</p>
</main></body></html>"#,
    )
}
