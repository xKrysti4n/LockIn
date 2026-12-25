use crate::catalog::SkinCatalogCache;
use crate::state::{
    now_epoch_ms, AgentMode, AppState, ChampAction, ChampSelectState, ChampSelectTimer,
    ClientCommand, CommandEnvelope, GamePhase, MasteryEntry, QueueState, ReadyCheckState, SkinInfo,
    TeamSlot,
};
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tracing::info;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MockStage {
    Lobby,
    Matchmaking,
    ReadyCheck { accepted_at: Option<u64>, declined_at: Option<u64> },
    ChampSelectBan,
    ChampSelectPick,
    ChampSelectFinalize,
    InProgress,
}

struct MockSim {
    stage: MockStage,
    stage_started_ms: u64,
    lcu_connected: bool,
    ddragon_version: String,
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
}

impl MockSim {
    fn new(ddragon_version: String, all_champion_ids: Vec<i64>) -> Self {
        Self {
            stage: MockStage::Matchmaking,
            stage_started_ms: now_epoch_ms(),
            lcu_connected: true,
            ddragon_version,
            local_ban_hover: 0,
            local_ban_locked: None,
            local_pick_hover: 0,
            local_pick_locked: None,
            spell1_id: 4,  // Flash on D
            spell2_id: 14, // Ignite on F
            selected_skin_id: 0,
            available_skins: Vec::new(),
            applied_rune_page_name: None,
            all_champion_ids,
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
        // Mark first 5 skins as owned in mock mode so both owned and locked states can be previewed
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
            MockStage::Lobby | MockStage::Matchmaking => {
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
                    self.local_ban_locked = Some(238); // Zed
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
                    self.local_pick_locked = Some(103); // Ahri
                }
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

        match self.stage {
            MockStage::Lobby => false,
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
                        self.set_stage(MockStage::ChampSelectBan);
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
                false
            }
            MockStage::ChampSelectPick => {
                if elapsed_ms >= 30_000 {
                    self.local_pick_locked =
                        Some(if self.local_pick_hover > 0 { self.local_pick_hover } else { 103 });
                    self.set_stage(MockStage::ChampSelectFinalize);
                    return true;
                }
                false
            }
            MockStage::ChampSelectFinalize => {
                if elapsed_ms >= 45_000 {
                    self.set_stage(MockStage::InProgress);
                    return true;
                }
                false
            }
            MockStage::InProgress => false,
        }
    }

    async fn handle_command(
        &mut self,
        cmd: ClientCommand,
        skin_cache: &SkinCatalogCache,
    ) -> Result<(), String> {
        match cmd {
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
                    "reset_lobby" => {
                        self.lcu_connected = true;
                        self.set_stage(MockStage::Lobby);
                    }
                    "toggle_lcu" => {
                        self.lcu_connected = !self.lcu_connected;
                    }
                    "advance_phase" => {
                        self.lcu_connected = true;
                        let next = match self.stage {
                            MockStage::Lobby => MockStage::Matchmaking,
                            MockStage::Matchmaking => MockStage::ReadyCheck {
                                accepted_at: None,
                                declined_at: None,
                            },
                            MockStage::ReadyCheck { .. } => MockStage::ChampSelectBan,
                            MockStage::ChampSelectBan => MockStage::ChampSelectPick,
                            MockStage::ChampSelectPick => MockStage::ChampSelectFinalize,
                            MockStage::ChampSelectFinalize => MockStage::InProgress,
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

    fn build_state(&self) -> AppState {
        let now = now_epoch_ms();
        let elapsed_ms = now.saturating_sub(self.stage_started_ms);

        let top_mastery = vec![
            MasteryEntry {
                champion_id: 103, // Ahri
                champion_level: 28,
                champion_points: 342_500,
            },
            MasteryEntry {
                champion_id: 157, // Yasuo
                champion_level: 21,
                champion_points: 218_900,
            },
            MasteryEntry {
                champion_id: 134, // Syndra
                champion_level: 17,
                champion_points: 164_200,
            },
            MasteryEntry {
                champion_id: 61, // Orianna
                champion_level: 15,
                champion_points: 131_800,
            },
            MasteryEntry {
                champion_id: 517, // Sylas
                champion_level: 13,
                champion_points: 109_400,
            },
            MasteryEntry {
                champion_id: 238, // Zed
                champion_level: 11,
                champion_points: 94_100,
            },
            MasteryEntry {
                champion_id: 112, // Viktor
                champion_level: 10,
                champion_points: 81_300,
            },
            MasteryEntry {
                champion_id: 99, // Lux
                champion_level: 9,
                champion_points: 67_000,
            },
        ];

        if !self.lcu_connected {
            return AppState {
                mode: AgentMode::Mock,
                lcu_connected: false,
                summoner_name: String::new(),
                ddragon_version: self.ddragon_version.clone(),
                phase: GamePhase::None,
                queue: None,
                ready_check: None,
                champ_select: None,
                top_mastery: Vec::new(),
                server_time_ms: now,
            };
        }

        let (phase, queue, ready_check, champ_select) = match self.stage {
            MockStage::Lobby => (GamePhase::Lobby, None, None, None),
            MockStage::Matchmaking => (
                GamePhase::Matchmaking,
                Some(QueueState {
                    time_in_queue: 14.0 + (elapsed_ms as f64 / 1000.0),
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
        let mut my_bans = vec![122, 141]; // Darius, Kayn
        if local_ban > 0 {
            my_bans.push(local_ban);
        }
        if !is_ban {
            my_bans.push(51); // Caitlyn
            my_bans.push(412); // Thresh
        }
        let their_bans = if is_ban {
            vec![157, 7, 64]
        } else {
            vec![157, 7, 64, 555, 266]
        };

        let local_champ = self.local_pick_locked.unwrap_or(self.local_pick_hover);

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
                assigned_position: "middle".into(),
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
            assigned_position: "middle".into(),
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
        }
    }
}

pub async fn run_mock_driver(
    ddragon_version: String,
    all_champion_ids: Vec<i64>,
    skin_cache: SkinCatalogCache,
    state_tx: watch::Sender<AppState>,
    mut cmd_rx: mpsc::Receiver<CommandEnvelope>,
) {
    info!("Starting Mock LCU simulator (starts in Matchmaking -> ReadyCheck in 6s)");
    let mut sim = MockSim::new(ddragon_version, all_champion_ids);
    let _ = state_tx.send(sim.build_state());

    let mut interval = tokio::time::interval(Duration::from_millis(250));

    loop {
        tokio::select! {
            _ = interval.tick() => {
                let prev_stage = sim.stage;
                if sim.tick() {
                    if prev_stage != MockStage::ChampSelectFinalize && sim.stage == MockStage::ChampSelectFinalize {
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
