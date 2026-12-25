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
            queue: None,
            ready_check: None,
            champ_select: None,
            top_mastery: Vec::new(),
            server_time_ms: now_epoch_ms(),
        }
    }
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
            Self::AcceptReadyCheck { request_id }
            | Self::DeclineReadyCheck { request_id }
            | Self::HoverChampion { request_id, .. }
            | Self::LockChampion { request_id, .. }
            | Self::SetSpells { request_id, .. }
            | Self::ApplyRunes { request_id, .. }
            | Self::SelectSkin { request_id, .. }
            | Self::MockAction { request_id, .. } => request_id.clone(),
            Self::Ping => None,
        }
    }
}

pub struct CommandEnvelope {
    pub command: ClientCommand,
    pub reply: oneshot::Sender<Result<(), String>>,
}
