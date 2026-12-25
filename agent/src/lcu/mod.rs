pub mod client;
pub mod discovery;
pub mod parser;

use crate::catalog::SkinCatalogCache;
use crate::lcu::client::LcuRestClient;
use crate::lcu::discovery::{discover_lcu, LcuCredentials};
use crate::lcu::parser::{
    conversation_display_name, parse_available_queues, parse_champ_select, parse_chat_message,
    parse_chat_messages, parse_conversations, parse_friends, parse_id_list, parse_lobby,
    parse_mastery, parse_queue_state, parse_ready_check, parse_received_invites,
    parse_skin_carousel, parse_summoner_id, parse_summoner_name,
};
use crate::runes::RuneEngine;
use crate::state::{
    default_game_queues, now_epoch_ms, sort_conversations, AgentMode, AppState, ChatConversation,
    ClientCommand, CommandEnvelope, GamePhase, SkinInfo,
};
use futures_util::{SinkExt, StreamExt};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, Error as RustlsError, SignatureScheme};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async_tls_with_config, Connector};
use tracing::{debug, info, warn};

/// Custom rustls verifier strictly used for LCU on `127.0.0.1` (Riot uses a self-signed cert).
#[derive(Debug)]
struct LocalhostLcuCertVerifier;

impl ServerCertVerifier for LocalhostLcuCertVerifier {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, RustlsError> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![
            SignatureScheme::RSA_PKCS1_SHA256,
            SignatureScheme::RSA_PKCS1_SHA384,
            SignatureScheme::RSA_PKCS1_SHA512,
            SignatureScheme::ECDSA_NISTP256_SHA256,
            SignatureScheme::ECDSA_NISTP384_SHA384,
            SignatureScheme::ECDSA_NISTP521_SHA512,
            SignatureScheme::RSA_PSS_SHA256,
            SignatureScheme::RSA_PSS_SHA384,
            SignatureScheme::RSA_PSS_SHA512,
            SignatureScheme::ED25519,
        ]
    }
}

fn build_lcu_tls_connector() -> Connector {
    let config = rustls::ClientConfig::builder()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(LocalhostLcuCertVerifier))
        .with_no_client_auth();
    Connector::Rustls(Arc::new(config))
}

struct SessionCache {
    local_summoner_id: i64,
    local_chat_id: String,
    last_local_champion_id: i64,
    pickable_ids: Vec<i64>,
    bannable_ids: Vec<i64>,
    available_skins: Vec<SkinInfo>,
    applied_rune_page_name: Option<String>,
}

impl SessionCache {
    fn new() -> Self {
        Self {
            local_summoner_id: 0,
            local_chat_id: String::new(),
            last_local_champion_id: 0,
            pickable_ids: Vec::new(),
            bannable_ids: Vec::new(),
            available_skins: Vec::new(),
            applied_rune_page_name: None,
        }
    }

    fn reset_champ_select(&mut self) {
        self.last_local_champion_id = 0;
        self.available_skins.clear();
        self.applied_rune_page_name = None;
    }
}

pub async fn run_lcu_driver(
    ddragon_version: String,
    explicit_lockfile: Option<PathBuf>,
    rune_engine: RuneEngine,
    skin_cache: SkinCatalogCache,
    state_tx: watch::Sender<AppState>,
    mut cmd_rx: mpsc::Receiver<CommandEnvelope>,
) {
    info!("Starting live LCU connector (auto-detecting League Client...)");
    let mut state = AppState::initial(AgentMode::Live, ddragon_version.clone());
    let _ = state_tx.send(state.clone());

    loop {
        let maybe_creds = tokio::task::spawn_blocking({
            let path = explicit_lockfile.clone();
            move || discover_lcu(path.as_deref())
        })
        .await
        .ok()
        .flatten();

        let Some(creds) = maybe_creds else {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(2)) => {}
                maybe_env = cmd_rx.recv() => {
                    let Some(env) = maybe_env else { return; };
                    let _ = env.reply.send(Err("League of Legends client is not running".into()));
                }
            }
            continue;
        };

        info!(port = creds.port, "Detected League Client; connecting to LCU");
        match run_connected_session(
            &creds,
            &mut state,
            &rune_engine,
            &skin_cache,
            &state_tx,
            &mut cmd_rx,
        )
        .await
        {
            Ok(()) => info!("LCU session ended cleanly"),
            Err(err) => warn!("LCU session disconnected: {err}"),
        }

        rune_engine.set_lcu_client(None).await;
        state = AppState::initial(AgentMode::Live, ddragon_version.clone());
        let _ = state_tx.send(state.clone());
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn run_connected_session(
    creds: &LcuCredentials,
    state: &mut AppState,
    rune_engine: &RuneEngine,
    skin_cache: &SkinCatalogCache,
    state_tx: &watch::Sender<AppState>,
    cmd_rx: &mut mpsc::Receiver<CommandEnvelope>,
) -> Result<(), String> {
    let rest = LcuRestClient::new(creds)?;

    let summoner_val = rest.get_json("/lol-summoner/v1/current-summoner").await?;
    rune_engine.set_lcu_client(Some(rest.clone())).await;

    state.lcu_connected = true;
    state.summoner_name = parse_summoner_name(&summoner_val);
    state.server_time_ms = now_epoch_ms();

    if let Ok(mastery_val) = rest
        .get_json("/lol-champion-mastery/v1/local-player/champion-mastery")
        .await
    {
        state.top_mastery = parse_mastery(&mastery_val);
    }

    let mut cache = SessionCache::new();
    cache.local_summoner_id = parse_summoner_id(&summoner_val);

    state.available_queues = match rest.get_json("/lol-game-queues/v1/queues").await {
        Ok(val) => parse_available_queues(&val),
        Err(_) => default_game_queues(),
    };

    if let Ok(friends_val) = rest.get_json("/lol-chat/v1/friends").await {
        state.friends = parse_friends(&friends_val);
    }

    if let Ok(me_val) = rest.get_json("/lol-chat/v1/me").await {
        cache.local_chat_id = me_val
            .get("id")
            .or_else(|| me_val.get("pid"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
    }

    if let Ok(inv_val) = rest.get_json("/lol-lobby/v2/received-invitations").await {
        state.received_invites =
            parse_received_invites(&inv_val, &state.friends, &state.available_queues);
    }

    if let Ok(conv_val) = rest.get_json("/lol-chat/v1/conversations").await {
        state.chats = parse_conversations(&conv_val, &cache.local_chat_id, &state.friends);
    }

    if let Ok(lobby_val) = rest.get_json("/lol-lobby/v2/lobby").await {
        state.lobby = parse_lobby(
            &lobby_val,
            cache.local_summoner_id,
            &state.friends,
            &state.available_queues,
        );
    }

    if let Ok(phase_val) = rest.get_json("/lol-gameflow/v1/gameflow-phase").await {
        if let Some(phase_str) = phase_val.as_str() {
            apply_phase_change(state, phase_str, &rest, skin_cache, &mut cache).await;
        }
    }
    let _ = state_tx.send(state.clone());

    let ws_url = format!("wss://127.0.0.1:{}/", creds.port);
    let mut req = ws_url.into_client_request().map_err(|e| e.to_string())?;
    req.headers_mut().insert(
        "Authorization",
        HeaderValue::from_str(rest.auth_header()).map_err(|e| e.to_string())?,
    );

    let connector = build_lcu_tls_connector();
    let (ws_stream, _) = connect_async_tls_with_config(req, None, false, Some(connector))
        .await
        .map_err(|e| format!("LCU WebSocket connect failed: {e}"))?;

    let (mut ws_write, mut ws_read) = ws_stream.split();
    ws_write
        .send(Message::Text(r#"[5, "OnJsonApiEvent"]"#.into()))
        .await
        .map_err(|e| format!("WAMP subscribe failed: {e}"))?;

    info!(summoner = %state.summoner_name, "Subscribed to LCU WAMP event stream");

    let mut poll_tick = tokio::time::interval(Duration::from_secs(1));
    let mut friend_tick = tokio::time::interval(Duration::from_secs(15));

    loop {
        tokio::select! {
            msg = ws_read.next() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        if handle_wamp_message(&text, state, &rest, skin_cache, &mut cache).await {
                            state.server_time_ms = now_epoch_ms();
                            let _ = state_tx.send(state.clone());
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        let _ = ws_write.send(Message::Pong(payload)).await;
                    }
                    Some(Ok(Message::Close(_))) => {
                        return Err("LCU closed WebSocket".into());
                    }
                    Some(Err(err)) => {
                        return Err(format!("LCU WebSocket read error: {err}"));
                    }
                    None => {
                        return Err("LCU WebSocket stream ended".into());
                    }
                    _ => {}
                }
            }
            _ = poll_tick.tick() => {
                if state.phase == GamePhase::Matchmaking {
                    if let Some(ref mut q) = state.queue {
                        if q.is_searching {
                            q.time_in_queue += 1.0;
                            state.server_time_ms = now_epoch_ms();
                            let _ = state_tx.send(state.clone());
                        }
                    }
                }
            }
            _ = friend_tick.tick() => {
                if matches!(state.phase, GamePhase::None | GamePhase::Lobby) {
                    if let Ok(val) = rest.get_json("/lol-chat/v1/friends").await {
                        state.friends = parse_friends(&val);
                        state.server_time_ms = now_epoch_ms();
                        let _ = state_tx.send(state.clone());
                    }
                }
            }
            maybe_env = cmd_rx.recv() => {
                let Some(env) = maybe_env else {
                    return Ok(());
                };
                let res = handle_live_command(env.command, state, &rest, &mut cache).await;
                if res.is_ok() {
                    state.server_time_ms = now_epoch_ms();
                    let _ = state_tx.send(state.clone());
                }
                let _ = env.reply.send(res);
            }
        }
    }
}

async fn apply_phase_change(
    state: &mut AppState,
    phase_str: &str,
    rest: &LcuRestClient,
    skin_cache: &SkinCatalogCache,
    cache: &mut SessionCache,
) {
    let phase = GamePhase::from_lcu_str(phase_str);
    debug!(?phase, "Gameflow phase updated");
    state.phase = phase.clone();

    match phase {
        GamePhase::Matchmaking => {
            state.ready_check = None;
            state.champ_select = None;
            cache.reset_champ_select();
            if let Ok(val) = rest.get_json("/lol-matchmaking/v1/search").await {
                state.queue = parse_queue_state(&val);
            }
        }
        GamePhase::ReadyCheck => {
            state.champ_select = None;
            cache.reset_champ_select();
            if let Ok(val) = rest.get_json("/lol-matchmaking/v1/ready-check").await {
                state.ready_check = parse_ready_check(&val);
            }
        }
        GamePhase::ChampSelect => {
            state.queue = None;
            state.ready_check = None;
            if let Ok(v) = rest
                .get_json("/lol-champ-select/v1/pickable-champion-ids")
                .await
            {
                cache.pickable_ids = parse_id_list(&v);
            }
            if let Ok(v) = rest
                .get_json("/lol-champ-select/v1/bannable-champion-ids")
                .await
            {
                cache.bannable_ids = parse_id_list(&v);
            }
            if let Ok(v) = rest
                .get_json("/lol-champ-select/v1/skin-carousel-skins")
                .await
            {
                cache.available_skins = parse_skin_carousel(&v, skin_cache);
            }
            if let Ok(val) = rest.get_json("/lol-champ-select/v1/session").await {
                state.champ_select = parse_champ_select(
                    &val,
                    cache.pickable_ids.clone(),
                    cache.bannable_ids.clone(),
                    cache.available_skins.clone(),
                    cache.applied_rune_page_name.clone(),
                );
            }
        }
        GamePhase::Lobby => {
            state.queue = None;
            state.ready_check = None;
            state.champ_select = None;
            cache.reset_champ_select();
            if let Ok(val) = rest.get_json("/lol-lobby/v2/lobby").await {
                state.lobby = parse_lobby(
                    &val,
                    cache.local_summoner_id,
                    &state.friends,
                    &state.available_queues,
                );
            }
        }
        GamePhase::None | GamePhase::EndOfGame => {
            state.lobby = None;
            state.queue = None;
            state.ready_check = None;
            state.champ_select = None;
            cache.reset_champ_select();
        }
        _ => {}
    }
}

async fn handle_wamp_message(
    raw: &str,
    state: &mut AppState,
    rest: &LcuRestClient,
    skin_cache: &SkinCatalogCache,
    cache: &mut SessionCache,
) -> bool {
    let Ok(val) = serde_json::from_str::<Value>(raw) else {
        return false;
    };
    let Some(arr) = val.as_array() else {
        return false;
    };
    if arr.len() < 3 || arr[0].as_i64() != Some(8) {
        return false;
    }
    let event = &arr[2];
    let Some(uri) = event.get("uri").and_then(Value::as_str) else {
        return false;
    };
    let event_type = event
        .get("eventType")
        .and_then(Value::as_str)
        .unwrap_or("");
    let data = event.get("data").unwrap_or(&Value::Null);

    match uri {
        "/lol-gameflow/v1/gameflow-phase" => {
            if let Some(phase_str) = data.as_str() {
                apply_phase_change(state, phase_str, rest, skin_cache, cache).await;
                return true;
            }
        }
        "/lol-lobby/v2/lobby" => {
            if event_type == "Delete" {
                state.lobby = None;
            } else {
                state.lobby = parse_lobby(
                    data,
                    cache.local_summoner_id,
                    &state.friends,
                    &state.available_queues,
                );
            }
            return true;
        }
        "/lol-chat/v1/friends" => {
            if let Ok(val) = rest.get_json("/lol-chat/v1/friends").await {
                state.friends = parse_friends(&val);
                return true;
            }
        }
        "/lol-lobby/v2/received-invitations" => {
            state.received_invites = if event_type == "Delete" {
                Vec::new()
            } else {
                parse_received_invites(data, &state.friends, &state.available_queues)
            };
            return true;
        }
        u if u.starts_with("/lol-chat/v1/conversations/") => {
            return handle_chat_event(u, event_type, data, state, cache);
        }
        "/lol-matchmaking/v1/search" => {
            if event_type == "Delete" {
                state.queue = None;
            } else {
                state.queue = parse_queue_state(data);
            }
            return true;
        }
        "/lol-matchmaking/v1/ready-check" => {
            if event_type == "Delete" {
                state.ready_check = None;
            } else {
                state.ready_check = parse_ready_check(data);
            }
            return true;
        }
        "/lol-champ-select/v1/pickable-champion-ids" => {
            cache.pickable_ids = parse_id_list(data);
            if let Some(ref mut cs) = state.champ_select {
                cs.pickable_champion_ids = cache.pickable_ids.clone();
                return true;
            }
        }
        "/lol-champ-select/v1/bannable-champion-ids" => {
            cache.bannable_ids = parse_id_list(data);
            if let Some(ref mut cs) = state.champ_select {
                cs.bannable_champion_ids = cache.bannable_ids.clone();
                return true;
            }
        }
        "/lol-champ-select/v1/skin-carousel-skins" => {
            if event_type == "Delete" {
                cache.available_skins.clear();
            } else {
                cache.available_skins = parse_skin_carousel(data, skin_cache);
            }
            if let Some(ref mut cs) = state.champ_select {
                cs.available_skins = cache.available_skins.clone();
                return true;
            }
        }
        "/lol-champ-select/v1/session" => {
            if event_type == "Delete" {
                state.champ_select = None;
                cache.reset_champ_select();
            } else {
                // If local champion just changed and skins are empty, proactively pull skin carousel
                let parsed = parse_champ_select(
                    data,
                    cache.pickable_ids.clone(),
                    cache.bannable_ids.clone(),
                    cache.available_skins.clone(),
                    cache.applied_rune_page_name.clone(),
                );
                if let Some(mut cs) = parsed {
                    let local_champ = cs
                        .my_team
                        .iter()
                        .find(|s| s.is_local_player)
                        .map(|s| s.champion_id)
                        .unwrap_or(0);
                    let champ_changed = local_champ > 0 && local_champ != cache.last_local_champion_id;
                    if champ_changed {
                        cache.last_local_champion_id = local_champ;
                        cache.applied_rune_page_name = None;
                        cs.applied_rune_page_name = None;
                    }
                    if local_champ > 0 && (champ_changed || cs.available_skins.is_empty()) {
                        if let Ok(v) = rest
                            .get_json("/lol-champ-select/v1/skin-carousel-skins")
                            .await
                        {
                            cache.available_skins = parse_skin_carousel(&v, skin_cache);
                            cs.available_skins = cache.available_skins.clone();
                        }
                    }
                    state.champ_select = Some(cs);
                }
            }
            return true;
        }
        _ => {}
    }

    false
}

async fn handle_live_command(
    cmd: ClientCommand,
    state: &mut AppState,
    rest: &LcuRestClient,
    cache: &mut SessionCache,
) -> Result<(), String> {
    match cmd {
        ClientCommand::CreateLobby { queue_id, .. } => {
            rest.create_lobby(queue_id).await?;
            if let Ok(val) = rest.get_json("/lol-lobby/v2/lobby").await {
                state.lobby = parse_lobby(
                    &val,
                    cache.local_summoner_id,
                    &state.friends,
                    &state.available_queues,
                );
            }
            Ok(())
        }
        ClientCommand::LeaveLobby { .. } => {
            rest.leave_lobby().await?;
            state.lobby = None;
            Ok(())
        }
        ClientCommand::SetPositions {
            first_preference,
            second_preference,
            ..
        } => {
            rest.set_position_preferences(&first_preference, &second_preference)
                .await
        }
        ClientCommand::InviteFriend { summoner_id, .. } => {
            rest.invite_to_lobby(summoner_id).await
        }
        ClientCommand::StartQueue { .. } => rest.start_matchmaking().await,
        ClientCommand::CancelQueue { .. } => rest.cancel_matchmaking().await,
        ClientCommand::RefreshFriends { .. } => {
            if let Ok(val) = rest.get_json("/lol-chat/v1/friends").await {
                state.friends = parse_friends(&val);
            }
            Ok(())
        }
        ClientCommand::AcceptInvite { invitation_id, .. } => {
            rest.accept_received_invite(&invitation_id).await?;
            state
                .received_invites
                .retain(|i| i.invitation_id != invitation_id);
            Ok(())
        }
        ClientCommand::DeclineInvite { invitation_id, .. } => {
            rest.decline_received_invite(&invitation_id).await?;
            state
                .received_invites
                .retain(|i| i.invitation_id != invitation_id);
            Ok(())
        }
        ClientCommand::OpenChat { chat_id, .. } => {
            if chat_id.is_empty() {
                return Err("This friend cannot receive messages".into());
            }
            if !state.chats.iter().any(|c| c.id == chat_id) {
                // Creating an already-existing conversation is harmless; ignore errors.
                let _ = rest.open_conversation(&chat_id).await;
            }
            let messages = match rest.get_conversation_messages(&chat_id).await {
                Ok(val) => parse_chat_messages(&val, &cache.local_chat_id),
                Err(_) => Vec::new(),
            };
            let conv = ensure_conversation(state, &chat_id, &serde_json::Value::Null);
            for m in messages {
                conv.push_message(m);
            }
            conv.unread_count = 0;
            sort_conversations(&mut state.chats);
            rest.mark_conversation_read(&chat_id).await;
            Ok(())
        }
        ClientCommand::SendChat { chat_id, body, .. } => {
            let text = body.trim();
            if text.is_empty() {
                return Err("Message is empty".into());
            }
            if text.chars().count() > 500 {
                return Err("Message is too long (max 500 characters)".into());
            }
            if !state.chats.iter().any(|c| c.id == chat_id) {
                let _ = rest.open_conversation(&chat_id).await;
            }
            let resp = rest.send_chat_message(&chat_id, text).await?;
            let parsed = parse_chat_message(&resp, &cache.local_chat_id);
            let conv = ensure_conversation(state, &chat_id, &serde_json::Value::Null);
            if let Some(mut msg) = parsed {
                msg.from_me = true;
                conv.push_message(msg);
            }
            conv.unread_count = 0;
            sort_conversations(&mut state.chats);
            Ok(())
        }
        ClientCommand::AcceptReadyCheck { .. } => rest.accept_ready_check().await,
        ClientCommand::DeclineReadyCheck { .. } => rest.decline_ready_check().await,
        ClientCommand::HoverChampion { champion_id, .. } => {
            let cs = state
                .champ_select
                .as_ref()
                .ok_or_else(|| "Not in Champion Select".to_string())?;
            let action = cs
                .local_action
                .as_ref()
                .ok_or_else(|| "No active or upcoming pick/ban action".to_string())?;
            rest.patch_champ_action(action.id, champion_id, false).await
        }
        ClientCommand::LockChampion { champion_id, .. } => {
            let cs = state
                .champ_select
                .as_ref()
                .ok_or_else(|| "Not in Champion Select".to_string())?;
            let action = cs
                .local_action
                .as_ref()
                .ok_or_else(|| "No active pick/ban action".to_string())?;
            if !action.is_in_progress {
                return Err("Wait until it is your turn to lock in".to_string());
            }
            rest.patch_champ_action(action.id, champion_id, true).await
        }
        ClientCommand::SetSpells {
            spell1_id,
            spell2_id,
            ..
        } => rest.set_my_spells(spell1_id, spell2_id).await,
        ClientCommand::ApplyRunes {
            name,
            primary_style_id,
            sub_style_id,
            selected_perk_ids,
            ..
        } => {
            rest.import_rune_page(&name, primary_style_id, sub_style_id, &selected_perk_ids)
                .await?;
            cache.applied_rune_page_name = Some(name.clone());
            if let Some(ref mut cs) = state.champ_select {
                cs.applied_rune_page_name = Some(name);
            }
            Ok(())
        }
        ClientCommand::SelectSkin { skin_id, .. } => rest.set_my_skin(skin_id).await,
        ClientCommand::RerollChampion { .. } => rest.reroll_champion().await,
        ClientCommand::SwapBenchChampion { champion_id, .. } => {
            rest.swap_bench_champion(champion_id).await
        }
        ClientCommand::RequestTrade { trade_id, .. } => rest.request_trade(trade_id).await,
        ClientCommand::AcceptTrade { trade_id, .. } => rest.accept_trade(trade_id).await,
        ClientCommand::DeclineTrade { trade_id, .. } => {
            let is_sent = state
                .champ_select
                .as_ref()
                .and_then(|cs| cs.trades.iter().find(|t| t.id == trade_id))
                .map(|t| t.state == "SENT")
                .unwrap_or(false);
            if is_sent {
                rest.cancel_trade(trade_id).await
            } else {
                rest.decline_trade(trade_id).await
            }
        }
        ClientCommand::MockAction { .. } => {
            Err("Mock controls are only available when running with --mock".into())
        }
        ClientCommand::Ping => Ok(()),
    }
}

/// Percent-decode an LCU URI path segment (conversation ids arrive as `abc%40eu1.pvp.net`).
fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(&raw[i + 1..i + 3], 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Find (or create) a tracked conversation by chat id.
fn ensure_conversation<'a>(
    state: &'a mut AppState,
    chat_id: &str,
    conv_json: &Value,
) -> &'a mut ChatConversation {
    if let Some(idx) = state.chats.iter().position(|c| c.id == chat_id) {
        return &mut state.chats[idx];
    }
    let name = conversation_display_name(conv_json, chat_id, &state.friends);
    state.chats.push(ChatConversation {
        id: chat_id.to_string(),
        name,
        unread_count: 0,
        messages: Vec::new(),
    });
    let last = state.chats.len() - 1;
    &mut state.chats[last]
}

/// Handle `/lol-chat/v1/conversations/{id}` and `/lol-chat/v1/conversations/{id}/messages/{msgId}`.
fn handle_chat_event(
    uri: &str,
    event_type: &str,
    data: &Value,
    state: &mut AppState,
    cache: &SessionCache,
) -> bool {
    let rest_path = &uri["/lol-chat/v1/conversations/".len()..];
    let segments: Vec<&str> = rest_path.split('/').collect();
    if segments.is_empty() || segments[0].is_empty() {
        return false;
    }
    let chat_id = percent_decode(segments[0]);

    match segments.as_slice() {
        // New chat message
        [_, "messages", _msg_id] if event_type == "Create" => {
            let Some(msg) = parse_chat_message(data, &cache.local_chat_id) else {
                return false;
            };
            // Only track 1:1 conversations (group/lobby chats use other id domains).
            if !chat_id.contains("pvp.net") || chat_id.contains("@champ-select") || chat_id.contains("@sec.") {
                return false;
            }
            let from_me = msg.from_me;
            let conv = ensure_conversation(state, &chat_id, &Value::Null);
            if conv.push_message(msg) && !from_me {
                conv.unread_count = conv.unread_count.saturating_add(1);
            }
            sort_conversations(&mut state.chats);
            true
        }
        // Conversation metadata update (unread counter etc.)
        [_] => {
            if data.get("type").and_then(Value::as_str) != Some("chat") {
                return false;
            }
            if event_type == "Delete" {
                let before = state.chats.len();
                state.chats.retain(|c| c.id != chat_id);
                return before != state.chats.len();
            }
            let unread = data
                .get("unreadMessageCount")
                .and_then(Value::as_u64)
                .map(|u| u as u32);
            let conv = ensure_conversation(state, &chat_id, data);
            let mut changed = false;
            if let Some(u) = unread {
                if conv.unread_count != u {
                    conv.unread_count = u;
                    changed = true;
                }
            }
            if let Some(m) = data
                .get("lastMessage")
                .and_then(|m| parse_chat_message(m, &cache.local_chat_id))
            {
                changed |= conv.push_message(m);
            }
            if changed {
                sort_conversations(&mut state.chats);
            }
            changed
        }
        _ => false,
    }
}
