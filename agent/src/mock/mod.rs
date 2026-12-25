use crate::catalog::SkinCatalogCache;
use crate::state::{
    default_game_queues, now_epoch_ms, sort_conversations, AgentMode, AppState, ChampAction,
    ChampSelectState, ChampSelectTimer, ChatConversation, ChatMessage, ClientCommand,
    CommandEnvelope, FriendInfo, GamePhase, GameQueueInfo, LobbyInvitation, LobbyMember,
    LobbyState, MasteryEntry, QueueState, ReadyCheckState, ReceivedInvite, SkinInfo, TeamSlot,
    TradeOffer,
};
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tracing::info;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MockStage {
    None,
    Lobby,
    Matchmaking,
    ReadyCheck { accepted_at: Option<u64>, declined_at: Option<u64> },
    ChampSelectBan,
    ChampSelectPick,
    ChampSelectFinalize,
    ChampSelectAram,
    InProgress,
}

struct PendingMockInvite {
    summoner_id: i64,
    invited_at_ms: u64,
}

struct PendingMockReply {
    chat_id: String,
    due_ms: u64,
    body: String,
}

const MOCK_REPLIES: &[&str] = &[
    "gg, inv me",
    "sure, 1 more game?",
    "im mid or jungle, ur call",
    "brb 2 min",
    "lets go ranked flex",
    "ok accepting now",
];

struct MockSim {
    stage: MockStage,
    stage_started_ms: u64,
    lcu_connected: bool,
    ddragon_version: String,
    queues: Vec<GameQueueInfo>,
    friends: Vec<FriendInfo>,
    active_queue_id: i64,
    first_position: String,
    second_position: String,
    party_member_ids: Vec<i64>,
    party_leader_id: i64,
    pending_invites: Vec<PendingMockInvite>,
    received_invites: Vec<ReceivedInvite>,
    auto_invite_sent: bool,
    started_ms: u64,
    chats: Vec<ChatConversation>,
    pending_replies: Vec<PendingMockReply>,
    msg_seq: u64,
    local_ban_hover: i64,
    local_ban_locked: Option<i64>,
    local_pick_hover: i64,
    local_pick_locked: Option<i64>,
    spell1_id: i64,
    spell2_id: i64,
    selected_skin_id: i64,
    available_skins: Vec<SkinInfo>,
    applied_rune_page_name: Option<String>,
    all_champion_ids: Vec<i64>,
    // ARAM simulator state
    aram_rerolls: i32,
    aram_bench: Vec<i64>,
    aram_ally_champs: [i64; 4],
    aram_reroll_pool: Vec<i64>,
    aram_pending_trade: Option<(i64, u64)>,
}

impl MockSim {
    fn new(ddragon_version: String, all_champion_ids: Vec<i64>) -> Self {
        Self {
            stage: MockStage::Lobby,
            stage_started_ms: now_epoch_ms(),
            lcu_connected: true,
            ddragon_version,
            queues: default_game_queues(),
            friends: mock_friends(),
            active_queue_id: 420,
            first_position: "MIDDLE".into(),
            second_position: "TOP".into(),
            party_member_ids: Vec::new(),
            party_leader_id: 1,
            pending_invites: Vec::new(),
            received_invites: Vec::new(),
            auto_invite_sent: false,
            started_ms: now_epoch_ms(),
            chats: mock_chats(),
            pending_replies: Vec::new(),
            msg_seq: 100,
            local_ban_hover: 0,
            local_ban_locked: None,
            local_pick_hover: 0,
            local_pick_locked: None,
            spell1_id: 4,
            spell2_id: 14,
            selected_skin_id: 0,
            available_skins: Vec::new(),
            applied_rune_page_name: None,
            all_champion_ids,
            aram_rerolls: 2,
            aram_bench: vec![103, 157, 222],
            aram_ally_champs: [81, 64, 412, 51],
            aram_reroll_pool: vec![238, 134, 61, 517, 145, 202, 84, 53],
            aram_pending_trade: None,
        }
    }

    fn current_local_champion_id(&self) -> i64 {
        self.local_pick_locked.unwrap_or(self.local_pick_hover)
    }

    async fn refresh_skins(&mut self, skin_cache: &SkinCatalogCache) {
        let champ_id = self.current_local_champion_id();
        if champ_id <= 0 {
            self.available_skins.clear();
            self.selected_skin_id = 0;
            return;
        }
        let mut skins = skin_cache.get_skins_for_champion(champ_id).await;
        for (idx, s) in skins.iter_mut().enumerate() {
            s.owned = idx < 5;
        }
        if !skins.iter().any(|s| s.id == self.selected_skin_id) {
            self.selected_skin_id = skins.first().map(|s| s.id).unwrap_or(champ_id * 1000);
        }
        self.available_skins = skins;
    }

    fn set_stage(&mut self, stage: MockStage) {
        self.stage = stage;
        self.stage_started_ms = now_epoch_ms();
        match stage {
            MockStage::None | MockStage::Lobby | MockStage::Matchmaking => {
                self.local_ban_hover = 0;
                self.local_ban_locked = None;
                self.local_pick_hover = 0;
                self.local_pick_locked = None;
                self.selected_skin_id = 0;
                self.available_skins.clear();
                self.applied_rune_page_name = None;
            }
            MockStage::ChampSelectBan => {
                self.local_ban_hover = 0;
                self.local_ban_locked = None;
                self.local_pick_hover = 0;
                self.local_pick_locked = None;
                self.selected_skin_id = 0;
                self.available_skins.clear();
                self.applied_rune_page_name = None;
            }
            MockStage::ChampSelectPick => {
                if self.local_ban_locked.is_none() {
                    self.local_ban_locked = Some(238);
                }
                self.local_pick_hover = 0;
                self.local_pick_locked = None;
                self.selected_skin_id = 0;
                self.available_skins.clear();
                self.applied_rune_page_name = None;
            }
            MockStage::ChampSelectFinalize => {
                if self.local_ban_locked.is_none() {
                    self.local_ban_locked = Some(238);
                }
                if self.local_pick_locked.is_none() {
                    self.local_pick_locked = Some(103);
                }
            }
            MockStage::ChampSelectAram => {
                self.active_queue_id = 450;
                self.local_ban_hover = 0;
                self.local_ban_locked = None;
                self.local_pick_hover = 99;
                self.local_pick_locked = Some(99); // Lux
                self.spell1_id = 4; // Flash
                self.spell2_id = 32; // Mark (Snowball)
                self.aram_rerolls = 2;
                self.aram_bench = vec![103, 157, 222]; // Ahri, Yasuo, Jinx
                self.aram_ally_champs = [81, 64, 412, 51]; // Ezreal, Lee Sin, Thresh, Caitlyn
                self.aram_reroll_pool = vec![238, 134, 61, 517, 145, 202, 84, 53];
                self.aram_pending_trade = None;
                self.selected_skin_id = 0;
                self.available_skins.clear();
                self.applied_rune_page_name = None;
            }
            _ => {}
        }
    }

    fn tick(&mut self) -> bool {
        if !self.lcu_connected {
            return false;
        }
        let now = now_epoch_ms();
        let elapsed_ms = now.saturating_sub(self.stage_started_ms);
        let mut changed = false;

        // Auto-accept pending friend invites after 1.5s in mock mode for a realistic feel
        if self.stage == MockStage::Lobby && !self.pending_invites.is_empty() {
            let mut still_pending = Vec::new();
            for inv in self.pending_invites.drain(..) {
                if now.saturating_sub(inv.invited_at_ms) >= 1_500 {
                    if !self.party_member_ids.contains(&inv.summoner_id) {
                        self.party_member_ids.push(inv.summoner_id);
                    }
                    changed = true;
                } else {
                    still_pending.push(inv);
                }
            }
            self.pending_invites = still_pending;
        }

        // Friend replies to your chat messages
        if !self.pending_replies.is_empty() {
            let mut still = Vec::new();
            for r in std::mem::take(&mut self.pending_replies) {
                if now >= r.due_ms {
                    self.msg_seq += 1;
                    let id = format!("mock-msg-{}", self.msg_seq);
                    if let Some(conv) = self.chats.iter_mut().find(|c| c.id == r.chat_id) {
                        conv.push_message(ChatMessage {
                            id,
                            body: r.body,
                            from_me: false,
                            timestamp_ms: now,
                        });
                        conv.unread_count = conv.unread_count.saturating_add(1);
                    }
                    sort_conversations(&mut self.chats);
                    changed = true;
                } else {
                    still.push(r);
                }
            }
            self.pending_replies = still;
        }

        // A friend invites you once, ~15s after the simulator starts (demo realism)
        if !self.auto_invite_sent
            && now.saturating_sub(self.started_ms) >= 15_000
            && matches!(self.stage, MockStage::None | MockStage::Lobby)
        {
            self.auto_invite_sent = true;
            self.push_received_invite(1002, 440);
            changed = true;
        }

        match self.stage {
            MockStage::None | MockStage::Lobby => changed,
            MockStage::Matchmaking => {
                if elapsed_ms >= 6_000 {
                    self.set_stage(MockStage::ReadyCheck {
                        accepted_at: None,
                        declined_at: None,
                    });
                }
                true
            }
            MockStage::ReadyCheck {
                accepted_at,
                declined_at,
            } => {
                if let Some(t) = accepted_at {
                    if now.saturating_sub(t) >= 700 {
                        if self.active_queue_id == 450 {
                            self.set_stage(MockStage::ChampSelectAram);
                        } else {
                            self.set_stage(MockStage::ChampSelectBan);
                        }
                    }
                    return true;
                }
                if let Some(t) = declined_at {
                    if now.saturating_sub(t) >= 700 {
                        self.set_stage(MockStage::Lobby);
                    }
                    return true;
                }
                if elapsed_ms >= 12_000 {
                    self.set_stage(MockStage::Lobby);
                }
                true
            }
            MockStage::ChampSelectBan => {
                if elapsed_ms >= 30_000 {
                    self.local_ban_locked =
                        Some(if self.local_ban_hover > 0 { self.local_ban_hover } else { 238 });
                    self.set_stage(MockStage::ChampSelectPick);
                    return true;
                }
                changed
            }
            MockStage::ChampSelectPick => {
                if elapsed_ms >= 30_000 {
                    self.local_pick_locked =
                        Some(if self.local_pick_hover > 0 { self.local_pick_hover } else { 103 });
                    self.set_stage(MockStage::ChampSelectFinalize);
                    return true;
                }
                changed
            }
            MockStage::ChampSelectFinalize => {
                if elapsed_ms >= 45_000 {
                    self.set_stage(MockStage::InProgress);
                    return true;
                }
                changed
            }
            MockStage::ChampSelectAram => {
                // Mock teammate accepts your trade request after 600ms
                if let Some((trade_id, due_ms)) = self.aram_pending_trade {
                    if now >= due_ms {
                        self.aram_pending_trade = None;
                        let ally_idx = (trade_id - 1) as usize;
                        if ally_idx < self.aram_ally_champs.len() {
                            let my_champ = self.local_pick_locked.unwrap_or(99);
                            let their_champ = self.aram_ally_champs[ally_idx];
                            self.aram_ally_champs[ally_idx] = my_champ;
                            self.local_pick_locked = Some(their_champ);
                            self.local_pick_hover = their_champ;
                            self.applied_rune_page_name = None;
                            changed = true;
                        }
                    }
                }
                if elapsed_ms >= 60_000 {
                    self.set_stage(MockStage::InProgress);
                    return true;
                }
                changed
            }
            MockStage::InProgress => changed,
        }
    }

    async fn handle_command(
        &mut self,
        cmd: ClientCommand,
        skin_cache: &SkinCatalogCache,
    ) -> Result<(), String> {
        match cmd {
            ClientCommand::CreateLobby { queue_id, .. } => {
                self.active_queue_id = queue_id;
                self.party_leader_id = 1;
                let max_party = self
                    .queues
                    .iter()
                    .find(|q| q.id == queue_id)
                    .map(|q| q.max_party_size as usize)
                    .unwrap_or(5);
                if self.party_member_ids.len() + 1 > max_party {
                    self.party_member_ids.truncate(max_party.saturating_sub(1));
                }
                self.set_stage(MockStage::Lobby);
                Ok(())
            }
            ClientCommand::LeaveLobby { .. } => {
                self.party_member_ids.clear();
                self.party_leader_id = 1;
                self.pending_invites.clear();
                self.set_stage(MockStage::None);
                Ok(())
            }
            ClientCommand::SetPositions {
                first_preference,
                second_preference,
                ..
            } => {
                self.first_position = first_preference;
                self.second_position = second_preference;
                Ok(())
            }
            ClientCommand::InviteFriend { summoner_id, .. } => {
                if self.stage == MockStage::None {
                    self.set_stage(MockStage::Lobby);
                }
                let max_party = self
                    .queues
                    .iter()
                    .find(|q| q.id == self.active_queue_id)
                    .map(|q| q.max_party_size as usize)
                    .unwrap_or(5);
                if self.party_member_ids.len() + self.pending_invites.len() + 1 >= max_party {
                    return Err(format!("Lobby is full (max {max_party} players)"));
                }
                if !self.party_member_ids.contains(&summoner_id)
                    && !self
                        .pending_invites
                        .iter()
                        .any(|i| i.summoner_id == summoner_id)
                {
                    self.pending_invites.push(PendingMockInvite {
                        summoner_id,
                        invited_at_ms: now_epoch_ms(),
                    });
                }
                Ok(())
            }
            ClientCommand::StartQueue { .. } => {
                self.set_stage(MockStage::Matchmaking);
                Ok(())
            }
            ClientCommand::CancelQueue { .. } => {
                if self.stage == MockStage::Matchmaking {
                    self.set_stage(MockStage::Lobby);
                }
                Ok(())
            }
            ClientCommand::RefreshFriends { .. } => Ok(()),
            ClientCommand::AcceptInvite { invitation_id, .. } => {
                let Some(pos) = self
                    .received_invites
                    .iter()
                    .position(|i| i.invitation_id == invitation_id)
                else {
                    return Err("Invitation is no longer available".to_string());
                };
                if matches!(
                    self.stage,
                    MockStage::Matchmaking
                        | MockStage::ReadyCheck { .. }
                        | MockStage::ChampSelectBan
                        | MockStage::ChampSelectPick
                        | MockStage::ChampSelectFinalize
                        | MockStage::InProgress
                ) {
                    return Err("Cannot join a lobby while in queue or in game".to_string());
                }
                let inv = self.received_invites.remove(pos);
                self.active_queue_id = if inv.queue_id > 0 { inv.queue_id } else { 400 };
                self.pending_invites.clear();
                self.party_member_ids = vec![inv.from_summoner_id];
                self.party_leader_id = inv.from_summoner_id;
                self.set_stage(MockStage::Lobby);
                Ok(())
            }
            ClientCommand::DeclineInvite { invitation_id, .. } => {
                self.received_invites
                    .retain(|i| i.invitation_id != invitation_id);
                Ok(())
            }
            ClientCommand::OpenChat { chat_id, .. } => {
                self.ensure_chat(&chat_id)?;
                if let Some(conv) = self.chats.iter_mut().find(|c| c.id == chat_id) {
                    conv.unread_count = 0;
                }
                Ok(())
            }
            ClientCommand::SendChat { chat_id, body, .. } => {
                let text = body.trim().to_string();
                if text.is_empty() {
                    return Err("Message is empty".to_string());
                }
                if text.chars().count() > 500 {
                    return Err("Message is too long (max 500 characters)".to_string());
                }
                self.ensure_chat(&chat_id)?;
                let now = now_epoch_ms();
                self.msg_seq += 1;
                let id = format!("mock-msg-{}", self.msg_seq);
                let reply_idx = (self.msg_seq as usize) % MOCK_REPLIES.len();
                let friend_online = self
                    .friends
                    .iter()
                    .find(|f| f.chat_id == chat_id)
                    .map(|f| f.availability != "offline")
                    .unwrap_or(false);
                if let Some(conv) = self.chats.iter_mut().find(|c| c.id == chat_id) {
                    conv.push_message(ChatMessage {
                        id,
                        body: text,
                        from_me: true,
                        timestamp_ms: now,
                    });
                    conv.unread_count = 0;
                }
                sort_conversations(&mut self.chats);
                if friend_online {
                    self.pending_replies.push(PendingMockReply {
                        chat_id,
                        due_ms: now + 1_400,
                        body: MOCK_REPLIES[reply_idx].to_string(),
                    });
                }
                Ok(())
            }
            ClientCommand::AcceptReadyCheck { .. } => {
                if let MockStage::ReadyCheck {
                    accepted_at: None,
                    declined_at: None,
                } = self.stage
                {
                    self.stage = MockStage::ReadyCheck {
                        accepted_at: Some(now_epoch_ms()),
                        declined_at: None,
                    };
                    Ok(())
                } else {
                    Err("Not in an active Ready Check".to_string())
                }
            }
            ClientCommand::DeclineReadyCheck { .. } => {
                if let MockStage::ReadyCheck {
                    accepted_at: None,
                    declined_at: None,
                } = self.stage
                {
                    self.stage = MockStage::ReadyCheck {
                        accepted_at: None,
                        declined_at: Some(now_epoch_ms()),
                    };
                    Ok(())
                } else {
                    Err("Not in an active Ready Check".to_string())
                }
            }
            ClientCommand::HoverChampion { champion_id, .. } => match self.stage {
                MockStage::ChampSelectBan => {
                    self.local_ban_hover = champion_id;
                    Ok(())
                }
                MockStage::ChampSelectPick => {
                    self.local_pick_hover = champion_id;
                    self.refresh_skins(skin_cache).await;
                    Ok(())
                }
                _ => Err("Cannot hover champion in the current phase".to_string()),
            },
            ClientCommand::LockChampion { champion_id, .. } => {
                if champion_id <= 0 {
                    return Err("Select a champion first".to_string());
                }
                match self.stage {
                    MockStage::ChampSelectBan => {
                        self.local_ban_hover = champion_id;
                        self.local_ban_locked = Some(champion_id);
                        self.set_stage(MockStage::ChampSelectPick);
                        Ok(())
                    }
                    MockStage::ChampSelectPick => {
                        self.local_pick_hover = champion_id;
                        self.local_pick_locked = Some(champion_id);
                        self.set_stage(MockStage::ChampSelectFinalize);
                        self.refresh_skins(skin_cache).await;
                        Ok(())
                    }
                    _ => Err("No active ban or pick action to lock in".to_string()),
                }
            }
            ClientCommand::SetSpells {
                spell1_id,
                spell2_id,
                ..
            } => {
                self.spell1_id = spell1_id;
                self.spell2_id = spell2_id;
                Ok(())
            }
            ClientCommand::ApplyRunes { name, .. } => {
                self.applied_rune_page_name = Some(name);
                Ok(())
            }
            ClientCommand::SelectSkin { skin_id, .. } => {
                if let Some(skin) = self.available_skins.iter().find(|s| s.id == skin_id) {
                    if !skin.owned {
                        return Err("You don't own this skin".to_string());
                    }
                }
                self.selected_skin_id = skin_id;
                Ok(())
            }
            ClientCommand::RerollChampion { .. } => {
                if self.stage != MockStage::ChampSelectAram {
                    return Err("Reroll is only available in ARAM".into());
                }
                if self.aram_rerolls <= 0 {
                    return Err("No rerolls remaining".into());
                }
                let next = self
                    .aram_reroll_pool
                    .pop()
                    .unwrap_or(103);
                let old = self.local_pick_locked.unwrap_or(99);
                self.aram_rerolls -= 1;
                if old > 0 && !self.aram_bench.contains(&old) {
                    self.aram_bench.push(old);
                }
                self.local_pick_locked = Some(next);
                self.local_pick_hover = next;
                self.applied_rune_page_name = None;
                self.refresh_skins(skin_cache).await;
                Ok(())
            }
            ClientCommand::SwapBenchChampion { champion_id, .. } => {
                if self.stage != MockStage::ChampSelectAram {
                    return Err("Bench swap is only available in ARAM".into());
                }
                let Some(pos) = self.aram_bench.iter().position(|&id| id == champion_id) else {
                    return Err("Champion is no longer on the bench".into());
                };
                let old = self.local_pick_locked.unwrap_or(99);
                self.aram_bench.remove(pos);
                if old > 0 && !self.aram_bench.contains(&old) {
                    self.aram_bench.push(old);
                }
                self.local_pick_locked = Some(champion_id);
                self.local_pick_hover = champion_id;
                self.applied_rune_page_name = None;
                self.refresh_skins(skin_cache).await;
                Ok(())
            }
            ClientCommand::RequestTrade { trade_id, .. } => {
                if self.stage != MockStage::ChampSelectAram {
                    return Err("Trade is only available in ARAM".into());
                }
                let ally_idx = (trade_id - 1) as usize;
                if ally_idx >= self.aram_ally_champs.len() {
                    return Err("Invalid trade offer".into());
                }
                self.aram_pending_trade = Some((trade_id, now_epoch_ms() + 600));
                Ok(())
            }
            ClientCommand::AcceptTrade { trade_id, .. } => {
                let ally_idx = (trade_id - 1) as usize;
                if ally_idx < self.aram_ally_champs.len() {
                    let my_champ = self.local_pick_locked.unwrap_or(99);
                    let their_champ = self.aram_ally_champs[ally_idx];
                    self.aram_ally_champs[ally_idx] = my_champ;
                    self.local_pick_locked = Some(their_champ);
                    self.local_pick_hover = their_champ;
                    self.applied_rune_page_name = None;
                    self.refresh_skins(skin_cache).await;
                }
                self.aram_pending_trade = None;
                Ok(())
            }
            ClientCommand::DeclineTrade { .. } => {
                self.aram_pending_trade = None;
                Ok(())
            }
            ClientCommand::MockAction { action, .. } => {
                match action.as_str() {
                    "start_queue" => {
                        self.lcu_connected = true;
                        self.set_stage(MockStage::Matchmaking);
                    }
                    "trigger_ready_check" => {
                        self.lcu_connected = true;
                        self.set_stage(MockStage::ReadyCheck {
                            accepted_at: None,
                            declined_at: None,
                        });
                    }
                    "go_ban" => {
                        self.lcu_connected = true;
                        self.set_stage(MockStage::ChampSelectBan);
                    }
                    "go_pick" => {
                        self.lcu_connected = true;
                        self.set_stage(MockStage::ChampSelectPick);
                    }
                    "go_finalize" => {
                        self.lcu_connected = true;
                        self.set_stage(MockStage::ChampSelectFinalize);
                        self.refresh_skins(skin_cache).await;
                    }
                    "go_aram" => {
                        self.lcu_connected = true;
                        self.set_stage(MockStage::ChampSelectAram);
                        self.refresh_skins(skin_cache).await;
                    }
                    "reset_lobby" => {
                        self.lcu_connected = true;
                        self.set_stage(MockStage::Lobby);
                    }
                    "receive_invite" => {
                        let from = self
                            .friends
                            .iter()
                            .filter(|f| f.availability == "chat")
                            .map(|f| f.summoner_id)
                            .find(|id| {
                                !self.party_member_ids.contains(id)
                                    && !self.received_invites.iter().any(|i| i.from_summoner_id == *id)
                            })
                            .unwrap_or(1002);
                        self.push_received_invite(from, 440);
                    }
                    "toggle_lcu" => {
                        self.lcu_connected = !self.lcu_connected;
                    }
                    "advance_phase" => {
                        self.lcu_connected = true;
                        let next = match self.stage {
                            MockStage::None => MockStage::Lobby,
                            MockStage::Lobby => MockStage::Matchmaking,
                            MockStage::Matchmaking => MockStage::ReadyCheck {
                                accepted_at: None,
                                declined_at: None,
                            },
                            MockStage::ReadyCheck { .. } => MockStage::ChampSelectBan,
                            MockStage::ChampSelectBan => MockStage::ChampSelectPick,
                            MockStage::ChampSelectPick => MockStage::ChampSelectFinalize,
                            MockStage::ChampSelectFinalize | MockStage::ChampSelectAram => MockStage::InProgress,
                            MockStage::InProgress => MockStage::Lobby,
                        };
                        self.set_stage(next);
                        if next == MockStage::ChampSelectFinalize {
                            self.refresh_skins(skin_cache).await;
                        }
                    }
                    other => return Err(format!("Unknown mock action: {other}")),
                }
                Ok(())
            }
            ClientCommand::Ping => Ok(()),
        }
    }

    fn push_received_invite(&mut self, from_summoner_id: i64, queue_id: i64) {
        if self
            .received_invites
            .iter()
            .any(|i| i.from_summoner_id == from_summoner_id)
        {
            return;
        }
        let from_name = self
            .friends
            .iter()
            .find(|f| f.summoner_id == from_summoner_id)
            .map(|f| f.name.clone())
            .unwrap_or_else(|| "A friend".to_string());
        let queue_name = self
            .queues
            .iter()
            .find(|q| q.id == queue_id)
            .map(|q| q.name.clone())
            .unwrap_or_else(|| format!("Queue #{queue_id}"));
        self.msg_seq += 1;
        self.received_invites.push(ReceivedInvite {
            invitation_id: format!("mock-recv-{}-{}", from_summoner_id, self.msg_seq),
            from_summoner_id,
            from_name,
            queue_id,
            queue_name,
            can_accept: true,
        });
    }

    fn ensure_chat(&mut self, chat_id: &str) -> Result<(), String> {
        if self.chats.iter().any(|c| c.id == chat_id) {
            return Ok(());
        }
        let friend = self
            .friends
            .iter()
            .find(|f| f.chat_id == chat_id)
            .ok_or_else(|| "Unknown friend".to_string())?;
        self.chats.push(ChatConversation {
            id: chat_id.to_string(),
            name: friend.name.clone(),
            unread_count: 0,
            messages: Vec::new(),
        });
        Ok(())
    }

    fn build_lobby(&self) -> Option<LobbyState> {
        if self.stage == MockStage::None {
            return None;
        }
        let q = self
            .queues
            .iter()
            .find(|q| q.id == self.active_queue_id)
            .cloned()
            .unwrap_or_else(|| self.queues[0].clone());

        let local_is_leader = self.party_leader_id == 1;
        let mut members = vec![LobbyMember {
            summoner_id: 1,
            puuid: "mock-local".into(),
            summoner_name: "LockInPlayer#EUW".into(),
            is_leader: local_is_leader,
            is_local: true,
            ready: true,
            first_position: self.first_position.clone(),
            second_position: self.second_position.clone(),
        }];

        for &sid in &self.party_member_ids {
            if let Some(f) = self.friends.iter().find(|x| x.summoner_id == sid) {
                members.push(LobbyMember {
                    summoner_id: f.summoner_id,
                    puuid: f.puuid.clone(),
                    summoner_name: f.name.clone(),
                    is_leader: f.summoner_id == self.party_leader_id,
                    is_local: false,
                    ready: true,
                    first_position: "JUNGLE".into(),
                    second_position: "FILL".into(),
                });
            }
        }

        let invitations = self
            .pending_invites
            .iter()
            .map(|inv| {
                let name = self
                    .friends
                    .iter()
                    .find(|f| f.summoner_id == inv.summoner_id)
                    .map(|f| f.name.clone())
                    .unwrap_or_else(|| format!("Friend #{}", inv.summoner_id));
                LobbyInvitation {
                    invitation_id: format!("mock-inv-{}", inv.summoner_id),
                    to_summoner_id: inv.summoner_id,
                    to_summoner_name: name,
                    state: "Pending".into(),
                }
            })
            .collect();

        Some(LobbyState {
            queue_id: q.id,
            queue_name: q.name,
            can_start_activity: local_is_leader,
            is_leader: local_is_leader,
            has_role_select: q.has_role_select,
            max_party_size: q.max_party_size,
            members,
            invitations,
        })
    }

    fn build_state(&self) -> AppState {
        let now = now_epoch_ms();
        let elapsed_ms = now.saturating_sub(self.stage_started_ms);

        let top_mastery = vec![
            MasteryEntry { champion_id: 103, champion_level: 28, champion_points: 342_500 },
            MasteryEntry { champion_id: 157, champion_level: 21, champion_points: 218_900 },
            MasteryEntry { champion_id: 134, champion_level: 17, champion_points: 164_200 },
            MasteryEntry { champion_id: 61, champion_level: 15, champion_points: 131_800 },
            MasteryEntry { champion_id: 517, champion_level: 13, champion_points: 109_400 },
            MasteryEntry { champion_id: 238, champion_level: 11, champion_points: 94_100 },
            MasteryEntry { champion_id: 112, champion_level: 10, champion_points: 81_300 },
            MasteryEntry { champion_id: 99, champion_level: 9, champion_points: 67_000 },
        ];

        if !self.lcu_connected {
            return AppState::initial(AgentMode::Mock, self.ddragon_version.clone());
        }

        let lobby = self.build_lobby();

        let (phase, queue, ready_check, champ_select) = match self.stage {
            MockStage::None => (GamePhase::None, None, None, None),
            MockStage::Lobby => (GamePhase::Lobby, None, None, None),
            MockStage::Matchmaking => (
                GamePhase::Matchmaking,
                Some(QueueState {
                    time_in_queue: 3.0 + (elapsed_ms as f64 / 1000.0),
                    estimated_queue_time: 75.0,
                    is_searching: true,
                }),
                None,
                None,
            ),
            MockStage::ReadyCheck {
                accepted_at,
                declined_at,
            } => {
                let player_response = if accepted_at.is_some() {
                    "Accepted"
                } else if declined_at.is_some() {
                    "Declined"
                } else {
                    "None"
                };
                let timer = (elapsed_ms as f64 / 1000.0).min(12.0);
                (
                    GamePhase::ReadyCheck,
                    None,
                    Some(ReadyCheckState {
                        state: "InProgress".to_string(),
                        player_response: player_response.to_string(),
                        timer,
                        max_timer: 12.0,
                    }),
                    None,
                )
            }
            MockStage::ChampSelectBan
            | MockStage::ChampSelectPick
            | MockStage::ChampSelectFinalize => (
                GamePhase::ChampSelect,
                None,
                None,
                Some(self.build_champ_select(now, elapsed_ms)),
            ),
            MockStage::ChampSelectAram => (
                GamePhase::ChampSelect,
                None,
                None,
                Some(self.build_aram_champ_select(now, elapsed_ms)),
            ),
            MockStage::InProgress => (
                GamePhase::InProgress,
                None,
                None,
                Some(self.build_champ_select(now, 0)),
            ),
        };

        AppState {
            mode: AgentMode::Mock,
            lcu_connected: true,
            summoner_name: "LockInPlayer#EUW".to_string(),
            ddragon_version: self.ddragon_version.clone(),
            phase,
            lobby,
            available_queues: self.queues.clone(),
            friends: self.friends.clone(),
            received_invites: self.received_invites.clone(),
            chats: self.chats.clone(),
            queue,
            ready_check,
            champ_select,
            top_mastery,
            server_time_ms: now,
        }
    }

    fn build_champ_select(&self, now: u64, elapsed_ms: u64) -> ChampSelectState {
        let total = if self.stage == MockStage::ChampSelectFinalize {
            45_000i64
        } else {
            30_000i64
        };
        let left = (total - elapsed_ms as i64).max(0);

        let is_ban = self.stage == MockStage::ChampSelectBan;
        let is_pick = self.stage == MockStage::ChampSelectPick;
        let is_final =
            self.stage == MockStage::ChampSelectFinalize || self.stage == MockStage::InProgress;

        let local_ban = self.local_ban_locked.unwrap_or(0);
        let mut my_bans = vec![122, 141];
        if local_ban > 0 {
            my_bans.push(local_ban);
        }
        if !is_ban {
            my_bans.push(51);
            my_bans.push(412);
        }
        let their_bans = if is_ban {
            vec![157, 7, 64]
        } else {
            vec![157, 7, 64, 555, 266]
        };

        let local_champ = self.local_pick_locked.unwrap_or(self.local_pick_hover);
        let assigned_pos = match self.first_position.as_str() {
            "TOP" => "top",
            "JUNGLE" => "jungle",
            "BOTTOM" => "bottom",
            "UTILITY" => "utility",
            _ => "middle",
        };

        let my_team = vec![
            TeamSlot {
                cell_id: 0,
                champion_id: if is_ban { 0 } else { 516 },
                champion_pick_intent: 516,
                assigned_position: "top".into(),
                spell1_id: 4,
                spell2_id: 12,
                selected_skin_id: 0,
                summoner_name: "TopDiffKing".into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: !is_ban,
            },
            TeamSlot {
                cell_id: 1,
                champion_id: if is_ban { 0 } else { 234 },
                champion_pick_intent: 234,
                assigned_position: "jungle".into(),
                spell1_id: 4,
                spell2_id: 11,
                selected_skin_id: 0,
                summoner_name: "SmiteStealer".into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: !is_ban,
            },
            TeamSlot {
                cell_id: 2,
                champion_id: if is_ban { 0 } else { local_champ },
                champion_pick_intent: if is_ban { 103 } else { 0 },
                assigned_position: assigned_pos.into(),
                spell1_id: self.spell1_id,
                spell2_id: self.spell2_id,
                selected_skin_id: self.selected_skin_id,
                summoner_name: "LockInPlayer".into(),
                is_local_player: true,
                is_acting_now: is_ban || is_pick,
                current_action_type: if is_ban {
                    Some("ban".into())
                } else if is_pick {
                    Some("pick".into())
                } else {
                    None
                },
                has_locked_in: self.local_pick_locked.is_some(),
            },
            TeamSlot {
                cell_id: 3,
                champion_id: if is_final { 145 } else { 0 },
                champion_pick_intent: 145,
                assigned_position: "bottom".into(),
                spell1_id: 4,
                spell2_id: 21,
                selected_skin_id: 0,
                summoner_name: "KiteMachine".into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: is_final,
            },
            TeamSlot {
                cell_id: 4,
                champion_id: if is_final { 111 } else { 0 },
                champion_pick_intent: 111,
                assigned_position: "utility".into(),
                spell1_id: 4,
                spell2_id: 14,
                selected_skin_id: 0,
                summoner_name: "HookedOnYou".into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: is_final,
            },
        ];

        let their_team = vec![
            TeamSlot {
                cell_id: 5,
                champion_id: if is_ban { 0 } else { 58 },
                champion_pick_intent: 0,
                assigned_position: "top".into(),
                spell1_id: 4,
                spell2_id: 12,
                selected_skin_id: 0,
                summoner_name: "Enemy Top".into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: !is_ban,
            },
            TeamSlot {
                cell_id: 6,
                champion_id: if is_ban { 0 } else { 59 },
                champion_pick_intent: 0,
                assigned_position: "jungle".into(),
                spell1_id: 4,
                spell2_id: 11,
                selected_skin_id: 0,
                summoner_name: "Enemy Jungle".into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: !is_ban,
            },
            TeamSlot {
                cell_id: 7,
                champion_id: if is_final { 134 } else { 0 },
                champion_pick_intent: 0,
                assigned_position: "middle".into(),
                spell1_id: 4,
                spell2_id: 12,
                selected_skin_id: 0,
                summoner_name: "Enemy Mid".into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: is_final,
            },
            TeamSlot {
                cell_id: 8,
                champion_id: if is_final { 222 } else { 0 },
                champion_pick_intent: 0,
                assigned_position: "bottom".into(),
                spell1_id: 4,
                spell2_id: 21,
                selected_skin_id: 0,
                summoner_name: "Enemy Bot".into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: is_final,
            },
            TeamSlot {
                cell_id: 9,
                champion_id: if is_final { 117 } else { 0 },
                champion_pick_intent: 0,
                assigned_position: "utility".into(),
                spell1_id: 4,
                spell2_id: 3,
                selected_skin_id: 0,
                summoner_name: "Enemy Support".into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: is_final,
            },
        ];

        let phase_str = if is_final {
            "FINALIZATION".to_string()
        } else {
            "BAN_PICK".to_string()
        };

        let local_action = if is_ban {
            Some(ChampAction {
                id: 102,
                action_type: "ban".into(),
                actor_cell_id: 2,
                champion_id: self.local_ban_hover,
                completed: false,
                is_in_progress: true,
                is_ally_action: true,
            })
        } else if is_pick {
            Some(ChampAction {
                id: 202,
                action_type: "pick".into(),
                actor_cell_id: 2,
                champion_id: self.local_pick_hover,
                completed: false,
                is_in_progress: true,
                is_ally_action: true,
            })
        } else {
            None
        };

        ChampSelectState {
            phase: phase_str.clone(),
            timer: ChampSelectTimer {
                phase: phase_str,
                adjusted_time_left_in_phase: left,
                total_time_in_phase: total,
                is_infinite: false,
                internal_now_in_epoch_ms: now,
            },
            local_player_cell_id: 2,
            assigned_position: assigned_pos.into(),
            my_team,
            their_team,
            my_bans,
            their_bans,
            local_action,
            pickable_champion_ids: self.all_champion_ids.clone(),
            bannable_champion_ids: self.all_champion_ids.clone(),
            available_skins: self.available_skins.clone(),
            applied_rune_page_name: self.applied_rune_page_name.clone(),
            has_simultaneous_bans: true,
            is_spectating: false,
            bench_enabled: false,
            rerolls_remaining: 0,
            bench_champions: Vec::new(),
            trades: Vec::new(),
        }
    }

    fn build_aram_champ_select(&self, now: u64, elapsed_ms: u64) -> ChampSelectState {
        let total = 60_000i64;
        let left = (total - elapsed_ms as i64).max(0);
        let local_champ = self.local_pick_locked.unwrap_or(99);
        let ally_names = ["HowlingAbyss", "SnowballKing", "PoroSnacks", "FreljordPro"];
        let ally_cells = [0i64, 1, 3, 4];

        let mut my_team = Vec::with_capacity(5);
        for (i, &cell) in ally_cells.iter().enumerate() {
            if i == 2 {
                my_team.push(TeamSlot {
                    cell_id: 2,
                    champion_id: local_champ,
                    champion_pick_intent: 0,
                    assigned_position: String::new(),
                    spell1_id: self.spell1_id,
                    spell2_id: self.spell2_id,
                    selected_skin_id: self.selected_skin_id,
                    summoner_name: "LockInPlayer#EUW".into(),
                    is_local_player: true,
                    is_acting_now: false,
                    current_action_type: None,
                    has_locked_in: true,
                });
            }
            my_team.push(TeamSlot {
                cell_id: cell,
                champion_id: self.aram_ally_champs[i],
                champion_pick_intent: 0,
                assigned_position: String::new(),
                spell1_id: 4,
                spell2_id: 32,
                selected_skin_id: 0,
                summoner_name: ally_names[i].into(),
                is_local_player: false,
                is_acting_now: false,
                current_action_type: None,
                has_locked_in: true,
            });
        }

        let trades: Vec<TradeOffer> = ally_cells
            .iter()
            .enumerate()
            .map(|(i, &cell)| {
                let id = (i + 1) as i64;
                let state = match self.aram_pending_trade {
                    Some((tid, _)) if tid == id => "SENT",
                    Some(_) => "BUSY",
                    None => "AVAILABLE",
                };
                TradeOffer {
                    id,
                    cell_id: cell,
                    state: state.into(),
                }
            })
            .collect();

        ChampSelectState {
            phase: "FINALIZATION".into(),
            timer: ChampSelectTimer {
                phase: "FINALIZATION".into(),
                adjusted_time_left_in_phase: left,
                total_time_in_phase: total,
                is_infinite: false,
                internal_now_in_epoch_ms: now,
            },
            local_player_cell_id: 2,
            assigned_position: String::new(),
            my_team,
            their_team: Vec::new(),
            my_bans: Vec::new(),
            their_bans: Vec::new(),
            local_action: None,
            pickable_champion_ids: self.all_champion_ids.clone(),
            bannable_champion_ids: Vec::new(),
            available_skins: self.available_skins.clone(),
            applied_rune_page_name: self.applied_rune_page_name.clone(),
            has_simultaneous_bans: false,
            is_spectating: false,
            bench_enabled: true,
            rerolls_remaining: self.aram_rerolls,
            bench_champions: self.aram_bench.clone(),
            trades,
        }
    }
}

fn mock_chats() -> Vec<ChatConversation> {
    let now = now_epoch_ms();
    let msg = |id: &str, body: &str, from_me: bool, ago_s: u64| ChatMessage {
        id: id.to_string(),
        body: body.to_string(),
        from_me,
        timestamp_ms: now.saturating_sub(ago_s * 1000),
    };
    let mut chats = vec![
        ChatConversation {
            id: "mock-f1@eu1.pvp.net".into(),
            name: "JungleDiff#EUW".into(),
            unread_count: 1,
            messages: vec![
                msg("mock-msg-1", "u on?", false, 420),
                msg("mock-msg-2", "ye 1 sec", true, 400),
                msg("mock-msg-3", "duo ranked? i'll jungle", false, 90),
            ],
        },
        ChatConversation {
            id: "mock-f3@eu1.pvp.net".into(),
            name: "SupportMain#EUW".into(),
            unread_count: 0,
            messages: vec![
                msg("mock-msg-4", "that lulu game was insane", true, 3_600),
                msg("mock-msg-5", "haha ty, gg", false, 3_500),
            ],
        },
    ];
    sort_conversations(&mut chats);
    chats
}

fn mock_friends() -> Vec<FriendInfo> {
    vec![
        FriendInfo {
            summoner_id: 1001,
            puuid: "mock-f1".into(),
            chat_id: "mock-f1@eu1.pvp.net".into(),
            name: "JungleDiff#EUW".into(),
            availability: "chat".into(),
            status_text: "Online".into(),
        },
        FriendInfo {
            summoner_id: 1002,
            puuid: "mock-f2".into(),
            chat_id: "mock-f2@eu1.pvp.net".into(),
            name: "KiteMaster#EUNE".into(),
            availability: "chat".into(),
            status_text: "Online".into(),
        },
        FriendInfo {
            summoner_id: 1003,
            puuid: "mock-f3".into(),
            chat_id: "mock-f3@eu1.pvp.net".into(),
            name: "SupportMain#EUW".into(),
            availability: "chat".into(),
            status_text: "Online".into(),
        },
        FriendInfo {
            summoner_id: 1004,
            puuid: "mock-f4".into(),
            chat_id: "mock-f4@eu1.pvp.net".into(),
            name: "FlashOnD#PL".into(),
            availability: "chat".into(),
            status_text: "Online".into(),
        },
        FriendInfo {
            summoner_id: 1005,
            puuid: "mock-f5".into(),
            chat_id: "mock-f5@eu1.pvp.net".into(),
            name: "AFKInBase#EUW".into(),
            availability: "away".into(),
            status_text: "Away".into(),
        },
        FriendInfo {
            summoner_id: 1006,
            puuid: "mock-f6".into(),
            chat_id: "mock-f6@eu1.pvp.net".into(),
            name: "RivenOneTrick#EUW".into(),
            availability: "dnd".into(),
            status_text: "In Game".into(),
        },
        FriendInfo {
            summoner_id: 1007,
            puuid: "mock-f7".into(),
            chat_id: "mock-f7@eu1.pvp.net".into(),
            name: "AramEnjoyer#PL".into(),
            availability: "offline".into(),
            status_text: "Offline".into(),
        },
    ]
}

pub async fn run_mock_driver(
    ddragon_version: String,
    all_champion_ids: Vec<i64>,
    skin_cache: SkinCatalogCache,
    state_tx: watch::Sender<AppState>,
    mut cmd_rx: mpsc::Receiver<CommandEnvelope>,
) {
    info!("Starting Mock LCU simulator (Lobby + Friends + Queue + ChampSelect)");
    let mut sim = MockSim::new(ddragon_version, all_champion_ids);
    let _ = state_tx.send(sim.build_state());

    let mut interval = tokio::time::interval(Duration::from_millis(250));

    loop {
        tokio::select! {
            _ = interval.tick() => {
                let prev_stage = sim.stage;
                let prev_champ = sim.current_local_champion_id();
                if sim.tick() {
                    if (prev_stage != MockStage::ChampSelectFinalize && sim.stage == MockStage::ChampSelectFinalize)
                        || (prev_stage != MockStage::ChampSelectAram && sim.stage == MockStage::ChampSelectAram)
                        || (sim.stage == MockStage::ChampSelectAram && sim.current_local_champion_id() != prev_champ)
                    {
                        sim.refresh_skins(&skin_cache).await;
                    }
                    let _ = state_tx.send(sim.build_state());
                }
            }
            maybe_env = cmd_rx.recv() => {
                let Some(env) = maybe_env else { break; };
                let res = sim.handle_command(env.command, &skin_cache).await;
                let _ = state_tx.send(sim.build_state());
                let _ = env.reply.send(res);
            }
        }
    }
}
