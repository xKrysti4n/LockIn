use crate::catalog::{loading_url_for, splash_url_for, SkinCatalogCache};
use crate::state::{
    now_epoch_ms, ChampAction, ChampSelectState, ChampSelectTimer, MasteryEntry, QueueState,
    ReadyCheckState, SkinInfo, TeamSlot,
};
use serde_json::Value;

pub fn parse_summoner_name(val: &Value) -> String {
    let game_name = val.get("gameName").and_then(Value::as_str).unwrap_or("");
    let tag_line = val.get("tagLine").and_then(Value::as_str).unwrap_or("");
    if !game_name.is_empty() && !tag_line.is_empty() {
        return format!("{game_name}#{tag_line}");
    }
    if !game_name.is_empty() {
        return game_name.to_string();
    }
    val.get("displayName")
        .and_then(Value::as_str)
        .unwrap_or("Summoner")
        .to_string()
}

pub fn parse_mastery(val: &Value) -> Vec<MasteryEntry> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let mut entries: Vec<MasteryEntry> = arr
        .iter()
        .filter_map(|item| {
            let champion_id = item.get("championId")?.as_i64()?;
            let champion_level = item
                .get("championLevel")
                .and_then(Value::as_i64)
                .unwrap_or(1) as i32;
            let champion_points = item
                .get("championPoints")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            Some(MasteryEntry {
                champion_id,
                champion_level,
                champion_points,
            })
        })
        .collect();
    entries.sort_by(|a, b| b.champion_points.cmp(&a.champion_points));
    entries.truncate(15);
    entries
}

pub fn parse_queue_state(val: &Value) -> Option<QueueState> {
    let search_state = val
        .get("searchState")
        .and_then(Value::as_str)
        .unwrap_or("");
    let is_currently_in_queue = val
        .get("isCurrentlyInQueue")
        .and_then(Value::as_bool)
        .unwrap_or(search_state == "Searching");
    let time_in_queue = val
        .get("timeInQueue")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let estimated_queue_time = val
        .get("estimatedQueueTime")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);

    Some(QueueState {
        time_in_queue,
        estimated_queue_time,
        is_searching: is_currently_in_queue,
    })
}

pub fn parse_ready_check(val: &Value) -> Option<ReadyCheckState> {
    let state = val
        .get("state")
        .and_then(Value::as_str)
        .unwrap_or("Invalid")
        .to_string();
    let player_response = val
        .get("playerResponse")
        .and_then(Value::as_str)
        .unwrap_or("None")
        .to_string();
    let timer = val.get("timer").and_then(Value::as_f64).unwrap_or(0.0);

    Some(ReadyCheckState {
        state,
        player_response,
        timer,
        max_timer: 12.0,
    })
}

pub fn parse_id_list(val: &Value) -> Vec<i64> {
    val.as_array()
        .map(|arr| arr.iter().filter_map(Value::as_i64).collect())
        .unwrap_or_default()
}

pub fn parse_skin_carousel(val: &Value, skin_cache: &SkinCatalogCache) -> Vec<SkinInfo> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };

    let mut skins = Vec::new();
    for item in arr {
        let Some(id) = item.get("id").and_then(Value::as_i64) else {
            continue;
        };
        let champ_id = item
            .get("championId")
            .and_then(Value::as_i64)
            .unwrap_or(id / 1000);
        let num = id % 1000;
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Classic")
            .to_string();
        let unlocked = item
            .get("unlocked")
            .and_then(Value::as_bool)
            .unwrap_or_else(|| {
                item.get("ownership")
                    .and_then(|o| o.get("owned"))
                    .and_then(Value::as_bool)
                    .unwrap_or(num == 0)
            });

        let (splash_url, loading_url) = match skin_cache.champion_key(champ_id) {
            Some(key) => (splash_url_for(key, num), loading_url_for(key, num)),
            None => (String::new(), String::new()),
        };

        skins.push(SkinInfo {
            id,
            num,
            name,
            owned: unlocked,
            splash_url,
            loading_url,
            is_chroma: false,
        });
    }

    // Sort owned skins first while keeping Classic first among owned
    skins.sort_by(|a, b| {
        b.owned
            .cmp(&a.owned)
            .then_with(|| a.num.cmp(&b.num))
    });
    skins
}

pub fn parse_champ_select(
    val: &Value,
    pickable_champion_ids: Vec<i64>,
    bannable_champion_ids: Vec<i64>,
    available_skins: Vec<SkinInfo>,
    applied_rune_page_name: Option<String>,
) -> Option<ChampSelectState> {
    let local_player_cell_id = val.get("localPlayerCellId")?.as_i64()?;
    let timer_obj = val.get("timer")?;
    let phase = timer_obj
        .get("phase")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let timer = ChampSelectTimer {
        phase: phase.clone(),
        adjusted_time_left_in_phase: timer_obj
            .get("adjustedTimeLeftInPhase")
            .and_then(Value::as_i64)
            .unwrap_or(0),
        total_time_in_phase: timer_obj
            .get("totalTimeInPhase")
            .and_then(Value::as_i64)
            .unwrap_or(30_000),
        is_infinite: timer_obj
            .get("isInfinite")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        internal_now_in_epoch_ms: timer_obj
            .get("internalNowInEpochMs")
            .and_then(Value::as_u64)
            .unwrap_or_else(now_epoch_ms),
    };

    // Flatten action groups
    let mut actions: Vec<ChampAction> = Vec::new();
    if let Some(groups) = val.get("actions").and_then(Value::as_array) {
        for group in groups {
            if let Some(arr) = group.as_array() {
                for a in arr {
                    let Some(id) = a.get("id").and_then(Value::as_i64) else {
                        continue;
                    };
                    let action_type = a
                        .get("type")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let actor_cell_id = a
                        .get("actorCellId")
                        .and_then(Value::as_i64)
                        .unwrap_or(-1);
                    let champion_id = a.get("championId").and_then(Value::as_i64).unwrap_or(0);
                    let completed = a
                        .get("completed")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let is_in_progress = a
                        .get("isInProgress")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let is_ally_action = a
                        .get("isAllyAction")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    actions.push(ChampAction {
                        id,
                        action_type,
                        actor_cell_id,
                        champion_id,
                        completed,
                        is_in_progress,
                        is_ally_action,
                    });
                }
            }
        }
    }

    let local_action = actions
        .iter()
        .find(|a| {
            a.actor_cell_id == local_player_cell_id
                && !a.completed
                && a.is_in_progress
                && (a.action_type == "ban" || a.action_type == "pick")
        })
        .or_else(|| {
            actions.iter().find(|a| {
                a.actor_cell_id == local_player_cell_id
                    && !a.completed
                    && (a.action_type == "ban" || a.action_type == "pick")
            })
        })
        .cloned();

    let parse_team = |key: &str, is_ally: bool| -> Vec<TeamSlot> {
        val.get(key)
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .enumerate()
                    .map(|(idx, slot)| {
                        let cell_id = slot.get("cellId").and_then(Value::as_i64).unwrap_or(-1);
                        let champion_id =
                            slot.get("championId").and_then(Value::as_i64).unwrap_or(0);
                        let champion_pick_intent = slot
                            .get("championPickIntent")
                            .and_then(Value::as_i64)
                            .unwrap_or(0);
                        let assigned_position = slot
                            .get("assignedPosition")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let spell1_id = slot.get("spell1Id").and_then(Value::as_i64).unwrap_or(0);
                        let spell2_id = slot.get("spell2Id").and_then(Value::as_i64).unwrap_or(0);
                        let selected_skin_id = slot
                            .get("selectedSkinId")
                            .and_then(Value::as_i64)
                            .unwrap_or(0);

                        let active_for_cell = actions.iter().find(|a| {
                            a.actor_cell_id == cell_id
                                && a.is_in_progress
                                && !a.completed
                                && (a.action_type == "ban" || a.action_type == "pick")
                        });
                        let pick_completed = actions.iter().any(|a| {
                            a.actor_cell_id == cell_id && a.action_type == "pick" && a.completed
                        });

                        let effective_champion_id = if champion_id > 0 {
                            champion_id
                        } else if let Some(act) = active_for_cell {
                            if act.action_type == "pick" && act.champion_id > 0 {
                                act.champion_id
                            } else {
                                0
                            }
                        } else {
                            0
                        };

                        let fallback_name = if cell_id == local_player_cell_id {
                            "You".to_string()
                        } else if is_ally {
                            format!("Ally {}", idx + 1)
                        } else {
                            format!("Enemy {}", idx + 1)
                        };

                        let summoner_name = slot
                            .get("gameName")
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty())
                            .map(ToString::to_string)
                            .unwrap_or(fallback_name);

                        TeamSlot {
                            cell_id,
                            champion_id: effective_champion_id,
                            champion_pick_intent,
                            assigned_position,
                            spell1_id,
                            spell2_id,
                            selected_skin_id,
                            summoner_name,
                            is_local_player: cell_id == local_player_cell_id,
                            is_acting_now: active_for_cell.is_some(),
                            current_action_type: active_for_cell.map(|a| a.action_type.clone()),
                            has_locked_in: pick_completed
                                || (champion_id > 0 && phase == "FINALIZATION"),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default()
    };

    let my_team = parse_team("myTeam", true);
    let their_team = parse_team("theirTeam", false);

    let assigned_position = my_team
        .iter()
        .find(|s| s.is_local_player)
        .map(|s| s.assigned_position.clone())
        .unwrap_or_default();

    let mut my_bans = val
        .get("bans")
        .and_then(|b| b.get("myTeamBans"))
        .map(parse_id_list)
        .unwrap_or_default();
    let mut their_bans = val
        .get("bans")
        .and_then(|b| b.get("theirTeamBans"))
        .map(parse_id_list)
        .unwrap_or_default();

    if my_bans.is_empty() && their_bans.is_empty() {
        for act in &actions {
            if act.action_type == "ban" && act.completed && act.champion_id > 0 {
                if act.is_ally_action {
                    my_bans.push(act.champion_id);
                } else {
                    their_bans.push(act.champion_id);
                }
            }
        }
    }

    let has_simultaneous_bans = val
        .get("hasSimultaneousBans")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let is_spectating = val
        .get("isSpectating")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    Some(ChampSelectState {
        phase,
        timer,
        local_player_cell_id,
        assigned_position,
        my_team,
        their_team,
        my_bans,
        their_bans,
        local_action,
        pickable_champion_ids,
        bannable_champion_ids,
        available_skins,
        applied_rune_page_name,
        has_simultaneous_bans,
        is_spectating,
    })
}
