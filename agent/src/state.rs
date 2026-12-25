use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::oneshot;

pub fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentMode {
    Live,
    Mock,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GamePhase {
    None,
    Lobby,
    Matchmaking,
    ReadyCheck,
    ChampSelect,
    InProgress,
    EndOfGame,
    Other(String),
}

impl GamePhase {
    pub fn from_lcu_str(raw: &str) -> Self {
        match raw {
            "None" => Self::None,
            "Lobby" => Self::Lobby,
            "Matchmaking" => Self::Matchmaking,
            "ReadyCheck" => Self::ReadyCheck,
            "ChampSelect" => Self::ChampSelect,
            "GameStart" | "InProgress" | "Reconnect" | "WaitingForStats" => Self::InProgress,
            "PreEndOfGame" | "EndOfGame" => Self::EndOfGame,
            other => Self::Other(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameQueueInfo {
    pub id: i64,
    pub name: String,
    pub short_name: String,
    pub map_name: String,
    pub has_role_select: bool,
    pub max_party_size: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LobbyMember {
    pub summoner_id: i64,
    pub puuid: String,
    pub summoner_name: String,
    pub is_leader: bool,
    pub is_local: bool,
    pub ready: bool,
    pub first_position: String,
    pub second_position: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LobbyInvitation {
    pub invitation_id: String,
    pub to_summoner_id: i64,
    pub to_summoner_name: String,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LobbyState {
    pub queue_id: i64,
    pub queue_name: String,
    pub can_start_activity: bool,
    pub is_leader: bool,
    pub has_role_select: bool,
    pub max_party_size: i32,
    pub members: Vec<LobbyMember>,
    pub invitations: Vec<LobbyInvitation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FriendInfo {
    pub summoner_id: i64,
    pub puuid: String,
    /// XMPP chat id (`pid`), used as the conversation id for direct messages.
    pub chat_id: String,
    pub name: String,
    pub availability: String,
    pub status_text: String,
}

/// A lobby invitation received from a friend ("X invited you to Ranked Flex").
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivedInvite {
    pub invitation_id: String,
    pub from_summoner_id: i64,
    pub from_name: String,
    pub queue_id: i64,
    pub queue_name: String,
    pub can_accept: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub body: String,
    pub from_me: bool,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatConversation {
    /// Conversation id (equal to the friend's chat id / pid).
    pub id: String,
    pub name: String,
    pub unread_count: u32,
    /// Most recent messages (oldest first), capped to keep state broadcasts small.
    pub messages: Vec<ChatMessage>,
}

pub const MAX_CHAT_MESSAGES: usize = 60;
pub const MAX_CHAT_CONVERSATIONS: usize = 30;

impl ChatConversation {
    pub fn push_message(&mut self, msg: ChatMessage) -> bool {
        if self.messages.iter().any(|m| m.id == msg.id) {
            return false;
        }
        self.messages.push(msg);
        self.messages.sort_by_key(|m| m.timestamp_ms);
        if self.messages.len() > MAX_CHAT_MESSAGES {
            let excess = self.messages.len() - MAX_CHAT_MESSAGES;
            self.messages.drain(..excess);
        }
        true
    }

    pub fn last_activity_ms(&self) -> u64 {
        self.messages.last().map(|m| m.timestamp_ms).unwrap_or(0)
    }
}

/// Sort conversations by most recent activity and cap their count.
pub fn sort_conversations(chats: &mut Vec<ChatConversation>) {
    chats.sort_by(|a, b| b.last_activity_ms().cmp(&a.last_activity_ms()));
    chats.truncate(MAX_CHAT_CONVERSATIONS);
}

/// Parse an ISO-8601 UTC timestamp like `2026-12-25T21:30:05.123Z` into epoch ms.
pub fn parse_iso8601_ms(raw: &str) -> Option<u64> {
    let b = raw.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let num = |s: &str| s.parse::<i64>().ok();
    let year = num(raw.get(0..4)?)?;
    let month = num(raw.get(5..7)?)?;
    let day = num(raw.get(8..10)?)?;
    let hour = num(raw.get(11..13)?)?;
    let min = num(raw.get(14..16)?)?;
    let sec = num(raw.get(17..19)?)?;
    let mut millis = 0i64;
    if b.len() > 20 && b[19] == b'.' {
        let frac: String = raw[20..].chars().take_while(|c| c.is_ascii_digit()).collect();
        if !frac.is_empty() {
            let padded = format!("{:0<3}", &frac[..frac.len().min(3)]);
            millis = padded.parse().unwrap_or(0);
        }
    }
    // Days from civil (Howard Hinnant's algorithm)
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let total = ((days * 24 + hour) * 60 + min) * 60 + sec;
    if total < 0 {
        return None;
    }
    Some(total as u64 * 1000 + millis as u64)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueState {
    pub time_in_queue: f64,
    pub estimated_queue_time: f64,
    pub is_searching: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadyCheckState {
    pub state: String,
    pub player_response: String,
    pub timer: f64,
    pub max_timer: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectTimer {
    pub phase: String,
    pub adjusted_time_left_in_phase: i64,
    pub total_time_in_phase: i64,
    pub is_infinite: bool,
    pub internal_now_in_epoch_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamSlot {
    pub cell_id: i64,
    pub champion_id: i64,
    pub champion_pick_intent: i64,
    pub assigned_position: String,
    pub spell1_id: i64,
    pub spell2_id: i64,
    pub selected_skin_id: i64,
    pub summoner_name: String,
    pub is_local_player: bool,
    pub is_acting_now: bool,
    pub current_action_type: Option<String>,
    pub has_locked_in: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampAction {
    pub id: i64,
    #[serde(rename = "type")]
    pub action_type: String,
    pub actor_cell_id: i64,
    pub champion_id: i64,
    pub completed: bool,
    pub is_in_progress: bool,
    pub is_ally_action: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinInfo {
    pub id: i64,
    pub num: i64,
    pub name: String,
    pub owned: bool,
    pub splash_url: String,
    pub loading_url: String,
    pub is_chroma: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeOffer {
    pub id: i64,
    pub cell_id: i64,
    /// "AVAILABLE" | "BUSY" | "RECEIVED" | "SENT" | "INVALID"
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectState {
    pub phase: String,
    pub timer: ChampSelectTimer,
    pub local_player_cell_id: i64,
    pub assigned_position: String,
    pub my_team: Vec<TeamSlot>,
    pub their_team: Vec<TeamSlot>,
    pub my_bans: Vec<i64>,
    pub their_bans: Vec<i64>,
    pub local_action: Option<ChampAction>,
    pub pickable_champion_ids: Vec<i64>,
    pub bannable_champion_ids: Vec<i64>,
    pub available_skins: Vec<SkinInfo>,
    pub applied_rune_page_name: Option<String>,
    pub has_simultaneous_bans: bool,
    pub is_spectating: bool,
    pub bench_enabled: bool,
    pub rerolls_remaining: i32,
    pub bench_champions: Vec<i64>,
    pub trades: Vec<TradeOffer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MasteryEntry {
    pub champion_id: i64,
    pub champion_level: i32,
    pub champion_points: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub mode: AgentMode,
    pub lcu_connected: bool,
    pub summoner_name: String,
    pub ddragon_version: String,
    pub phase: GamePhase,
    pub lobby: Option<LobbyState>,
    pub available_queues: Vec<GameQueueInfo>,
    pub friends: Vec<FriendInfo>,
    pub received_invites: Vec<ReceivedInvite>,
    pub chats: Vec<ChatConversation>,
    pub queue: Option<QueueState>,
    pub ready_check: Option<ReadyCheckState>,
    pub champ_select: Option<ChampSelectState>,
    pub top_mastery: Vec<MasteryEntry>,
    pub server_time_ms: u64,
}

impl AppState {
    pub fn initial(mode: AgentMode, ddragon_version: String) -> Self {
        Self {
            mode,
            lcu_connected: false,
            summoner_name: String::new(),
            ddragon_version,
            phase: GamePhase::None,
            lobby: None,
            available_queues: Vec::new(),
            friends: Vec::new(),
            received_invites: Vec::new(),
            chats: Vec::new(),
            queue: None,
            ready_check: None,
            champ_select: None,
            top_mastery: Vec::new(),
            server_time_ms: now_epoch_ms(),
        }
    }
}

pub fn default_game_queues() -> Vec<GameQueueInfo> {
    vec![
        GameQueueInfo {
            id: 420,
            name: "Ranked Solo/Duo".into(),
            short_name: "Solo/Duo".into(),
            map_name: "Summoner's Rift".into(),
            has_role_select: true,
            max_party_size: 2,
        },
        GameQueueInfo {
            id: 440,
            name: "Ranked Flex".into(),
            short_name: "Flex 5v5".into(),
            map_name: "Summoner's Rift".into(),
            has_role_select: true,
            max_party_size: 5,
        },
        GameQueueInfo {
            id: 400,
            name: "Normal Draft".into(),
            short_name: "Draft".into(),
            map_name: "Summoner's Rift".into(),
            has_role_select: true,
            max_party_size: 5,
        },
        GameQueueInfo {
            id: 480,
            name: "Swiftplay".into(),
            short_name: "Swiftplay".into(),
            map_name: "Summoner's Rift".into(),
            has_role_select: false,
            max_party_size: 5,
        },
        GameQueueInfo {
            id: 450,
            name: "ARAM".into(),
            short_name: "ARAM".into(),
            map_name: "Howling Abyss".into(),
            has_role_select: false,
            max_party_size: 5,
        },
        GameQueueInfo {
            id: 1700,
            name: "Arena".into(),
            short_name: "Arena".into(),
            map_name: "Rings of Wrath".into(),
            has_role_select: false,
            max_party_size: 2,
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionInfo {
    pub id: i64,
    pub key: String,
    pub name: String,
    pub title: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpellInfo {
    pub id: i64,
    pub key: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuneInfo {
    pub id: i64,
    pub key: String,
    pub name: String,
    pub icon: String,
    pub is_keystone: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuneTreeInfo {
    pub id: i64,
    pub key: String,
    pub name: String,
    pub icon: String,
    pub runes: Vec<RuneInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShardInfo {
    pub id: i64,
    pub name: String,
    pub short_label: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogData {
    pub version: String,
    pub champions: Vec<ChampionInfo>,
    pub spells: Vec<SpellInfo>,
    pub rune_trees: Vec<RuneTreeInfo>,
    pub shards: Vec<ShardInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuneBuild {
    pub id: String,
    pub label: String,
    pub source: String,
    pub role: String,
    pub patch: String,
    pub win_rate: Option<f64>,
    pub pick_rate: Option<f64>,
    pub matches: Option<u32>,
    pub primary_style_id: i64,
    pub sub_style_id: i64,
    pub selected_perk_ids: Vec<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunesResponse {
    pub champion_id: i64,
    pub role: String,
    pub builds: Vec<RuneBuild>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    State {
        payload: AppState,
    },
    Ack {
        #[serde(rename = "requestId")]
        request_id: Option<String>,
        ok: bool,
        error: Option<String>,
    },
    Pong {
        #[serde(rename = "serverTimeMs")]
        server_time_ms: u64,
    },
    Error {
        message: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientCommand {
    CreateLobby {
        #[serde(rename = "queueId")]
        queue_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    LeaveLobby {
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    SetPositions {
        #[serde(rename = "firstPreference")]
        first_preference: String,
        #[serde(rename = "secondPreference")]
        second_preference: String,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    InviteFriend {
        #[serde(rename = "summonerId")]
        summoner_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    StartQueue {
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    CancelQueue {
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    RefreshFriends {
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    AcceptInvite {
        #[serde(rename = "invitationId")]
        invitation_id: String,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    DeclineInvite {
        #[serde(rename = "invitationId")]
        invitation_id: String,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    OpenChat {
        #[serde(rename = "chatId")]
        chat_id: String,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    SendChat {
        #[serde(rename = "chatId")]
        chat_id: String,
        body: String,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    AcceptReadyCheck {
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    DeclineReadyCheck {
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    HoverChampion {
        #[serde(rename = "championId")]
        champion_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    LockChampion {
        #[serde(rename = "championId")]
        champion_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    SetSpells {
        #[serde(rename = "spell1Id")]
        spell1_id: i64,
        #[serde(rename = "spell2Id")]
        spell2_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    ApplyRunes {
        name: String,
        #[serde(rename = "primaryStyleId")]
        primary_style_id: i64,
        #[serde(rename = "subStyleId")]
        sub_style_id: i64,
        #[serde(rename = "selectedPerkIds")]
        selected_perk_ids: Vec<i64>,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    SelectSkin {
        #[serde(rename = "skinId")]
        skin_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    RerollChampion {
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    SwapBenchChampion {
        #[serde(rename = "championId")]
        champion_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    RequestTrade {
        #[serde(rename = "tradeId")]
        trade_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    AcceptTrade {
        #[serde(rename = "tradeId")]
        trade_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    DeclineTrade {
        #[serde(rename = "tradeId")]
        trade_id: i64,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    MockAction {
        action: String,
        #[serde(rename = "requestId")]
        request_id: Option<String>,
    },
    Ping,
}

impl ClientCommand {
    pub fn request_id(&self) -> Option<String> {
        match self {
            Self::CreateLobby { request_id, .. }
            | Self::LeaveLobby { request_id }
            | Self::SetPositions { request_id, .. }
            | Self::InviteFriend { request_id, .. }
            | Self::StartQueue { request_id }
            | Self::CancelQueue { request_id }
            | Self::RefreshFriends { request_id }
            | Self::AcceptInvite { request_id, .. }
            | Self::DeclineInvite { request_id, .. }
            | Self::OpenChat { request_id, .. }
            | Self::SendChat { request_id, .. }
            | Self::AcceptReadyCheck { request_id }
            | Self::DeclineReadyCheck { request_id }
            | Self::HoverChampion { request_id, .. }
            | Self::LockChampion { request_id, .. }
            | Self::SetSpells { request_id, .. }
            | Self::ApplyRunes { request_id, .. }
            | Self::SelectSkin { request_id, .. }
            | Self::RerollChampion { request_id }
            | Self::SwapBenchChampion { request_id, .. }
            | Self::RequestTrade { request_id, .. }
            | Self::AcceptTrade { request_id, .. }
            | Self::DeclineTrade { request_id, .. }
            | Self::MockAction { request_id, .. } => request_id.clone(),
            Self::Ping => None,
        }
    }
}

pub struct CommandEnvelope {
    pub command: ClientCommand,
    pub reply: oneshot::Sender<Result<(), String>>,
}
