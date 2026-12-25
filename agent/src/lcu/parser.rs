use crate::catalog::{loading_url_for, splash_url_for, SkinCatalogCache};
use crate::state::{
    default_game_queues, now_epoch_ms, parse_iso8601_ms, sort_conversations, ChampAction,
    ChampSelectState, ChampSelectTimer, ChatConversation, ChatMessage, FriendInfo, GameQueueInfo,
    LobbyInvitation, LobbyMember, LobbyState, MasteryEntry, QueueState, ReadyCheckState,
    ReceivedInvite, SkinInfo, TeamSlot, TradeOffer, MAX_CHAT_MESSAGES,
};
use serde_json::Value;

pub fn parse_summoner_id(val: &Value) -> i64 {
    val.get("summonerId").and_then(Value::as_i64).unwrap_or(0)
}

/// `/lol-lobby/v2/received-invitations` -> pending invites from friends.
pub fn parse_received_invites(
    val: &Value,
    friends: &[FriendInfo],
    queues: &[GameQueueInfo],
) -> Vec<ReceivedInvite> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|inv| {
            let state = inv.get("state").and_then(Value::as_str).unwrap_or("");
            if state != "Pending" {
                return None;
            }
            let invitation_id = inv
                .get("invitationId")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())?
                .to_string();
            let from_summoner_id = inv
                .get("fromSummonerId")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            let from_name = friends
                .iter()
                .find(|f| f.summoner_id == from_summoner_id)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| "A friend".to_string());
            let queue_id = inv
                .get("gameConfig")
                .and_then(|g| g.get("queueId"))
                .and_then(Value::as_i64)
                .unwrap_or(0);
            let queue_name = queues
                .iter()
                .find(|q| q.id == queue_id)
                .map(|q| q.name.clone())
                .unwrap_or_else(|| {
                    if queue_id > 0 {
                        format!("Queue #{queue_id}")
                    } else {
                        "Custom Lobby".to_string()
                    }
                });
            let can_accept = inv
                .get("canAcceptInvitation")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            Some(ReceivedInvite {
                invitation_id,
                from_summoner_id,
                from_name,
                queue_id,
                queue_name,
                can_accept,
            })
        })
        .collect()
}

/// Parse a single LCU chat message object. Returns `None` for non-chat (system) messages.
pub fn parse_chat_message(val: &Value, local_chat_id: &str) -> Option<ChatMessage> {
    let kind = val.get("type").and_then(Value::as_str).unwrap_or("chat");
    if kind != "chat" {
        return None;
    }
    let id = val.get("id").and_then(Value::as_str)?.to_string();
    let body = val.get("body").and_then(Value::as_str).unwrap_or("").to_string();
    if body.is_empty() {
        return None;
    }
    let from_id = val.get("fromId").and_then(Value::as_str).unwrap_or("");
    let from_me = !local_chat_id.is_empty() && from_id == local_chat_id;
    let timestamp_ms = val
        .get("timestamp")
        .and_then(Value::as_str)
        .and_then(parse_iso8601_ms)
        .unwrap_or_else(now_epoch_ms);
    Some(ChatMessage {
        id,
        body,
        from_me,
        timestamp_ms,
    })
}

pub fn parse_chat_messages(val: &Value, local_chat_id: &str) -> Vec<ChatMessage> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let mut msgs: Vec<ChatMessage> = arr
        .iter()
        .filter_map(|m| parse_chat_message(m, local_chat_id))
        .collect();
    msgs.sort_by_key(|m| m.timestamp_ms);
    if msgs.len() > MAX_CHAT_MESSAGES {
        let excess = msgs.len() - MAX_CHAT_MESSAGES;
        msgs.drain(..excess);
    }
    msgs
}

/// Display name for a conversation, preferring the friends list name (`Name#TAG`).
pub fn conversation_display_name(conv: &Value, chat_id: &str, friends: &[FriendInfo]) -> String {
    if let Some(f) = friends.iter().find(|f| f.chat_id == chat_id) {
        return f.name.clone();
    }
    let game_name = conv.get("gameName").and_then(Value::as_str).unwrap_or("");
    let tag = conv.get("gameTag").and_then(Value::as_str).unwrap_or("");
    if !game_name.is_empty() && !tag.is_empty() {
        return format!("{game_name}#{tag}");
    }
    conv.get("name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("Friend")
        .to_string()
}

/// `/lol-chat/v1/conversations` -> 1:1 chat conversations (without message history; only lastMessage).
pub fn parse_conversations(
    val: &Value,
    local_chat_id: &str,
    friends: &[FriendInfo],
) -> Vec<ChatConversation> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let mut out: Vec<ChatConversation> = arr
        .iter()
        .filter(|c| c.get("type").and_then(Value::as_str) == Some("chat"))
        .filter_map(|c| {
            let id = c.get("id").and_then(Value::as_str)?.to_string();
            let name = conversation_display_name(c, &id, friends);
            let unread_count = c
                .get("unreadMessageCount")
                .and_then(Value::as_u64)
                .unwrap_or(0) as u32;
            let messages = c
                .get("lastMessage")
                .and_then(|m| parse_chat_message(m, local_chat_id))
                .into_iter()
                .collect();
            Some(ChatConversation {
                id,
                name,
                unread_count,
                messages,
            })
        })
        .collect();
    sort_conversations(&mut out);
    out
}

pub fn parse_available_queues(val: &Value) -> Vec<GameQueueInfo> {
    let Some(arr) = val.as_array() else {
        return default_game_queues();
    };

    // Priority order for popular League queues
    let priority: &[i64] = &[420, 440, 400, 480, 490, 450, 1700, 1900, 900, 1090, 1100];
    let mut found: Vec<GameQueueInfo> = Vec::new();

    for q in arr {
        let id = q.get("id").and_then(Value::as_i64).unwrap_or(0);
        let avail = q
            .get("queueAvailability")
            .and_then(Value::as_str)
            .unwrap_or("");
        if avail != "Available" || !priority.contains(&id) {
            continue;
        }
        if found.iter().any(|x| x.id == id) {
            continue;
        }

        let raw_name = q
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("Queue");
        let short_name = match id {
            420 => "Solo/Duo".to_string(),
            440 => "Flex 5v5".to_string(),
            400 => "Draft".to_string(),
            480 => "Swiftplay".to_string(),
            490 => "Quickplay".to_string(),
            450 => "ARAM".to_string(),
            1700 => "Arena".to_string(),
            1900 => "URF".to_string(),
            900 => "ARURF".to_string(),
            1090 => "TFT Normal".to_string(),
            1100 => "TFT Ranked".to_string(),
            _ => raw_name.to_string(),
        };
        let map_id = q.get("mapId").and_then(Value::as_i64).unwrap_or(11);
        let map_name = match map_id {
            11 => "Summoner's Rift",
            12 => "Howling Abyss",
            30 => "Rings of Wrath",
            22 => "Convergence",
            _ => "Rift",
        }
        .to_string();

        let has_role_select = q
            .get("showPositionSelector")
            .and_then(Value::as_bool)
            .unwrap_or(matches!(id, 400 | 420 | 440));
        let max_party_size = q
            .get("maximumParticipantListSize")
            .and_then(Value::as_i64)
            .unwrap_or(if id == 420 || id == 1700 { 2 } else { 5 }) as i32;

        found.push(GameQueueInfo {
            id,
            name: raw_name.to_string(),
            short_name,
            map_name,
            has_role_select,
            max_party_size,
        });
    }

    if found.is_empty() {
        return default_game_queues();
    }

    found.sort_by_key(|q| priority.iter().position(|&p| p == q.id).unwrap_or(99));
    found
}

pub fn parse_friends(val: &Value) -> Vec<FriendInfo> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };

    let mut friends: Vec<FriendInfo> = arr
        .iter()
        .filter_map(|f| {
            let summoner_id = f.get("summonerId").and_then(Value::as_i64).unwrap_or(0);
            if summoner_id <= 0 {
                return None;
            }
            let puuid = f
                .get("puuid")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let chat_id = f
                .get("pid")
                .or_else(|| f.get("id"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let game_name = f.get("gameName").and_then(Value::as_str).unwrap_or("");
            let tag = f
                .get("gameTag")
                .or_else(|| f.get("tagLine"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let name = if !game_name.is_empty() && !tag.is_empty() {
                format!("{game_name}#{tag}")
            } else if !game_name.is_empty() {
                game_name.to_string()
            } else {
                f.get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("Friend")
                    .to_string()
            };

            let availability = f
                .get("availability")
                .and_then(Value::as_str)
                .unwrap_or("offline")
                .to_ascii_lowercase();

            let game_status = f
                .get("lol")
                .and_then(|l| l.get("gameStatus"))
                .and_then(Value::as_str)
                .unwrap_or("");

            let status_text = match availability.as_str() {
                "chat" => match game_status {
                    "inQueue" => "In Queue",
                    "hosting_Ranked_Solo_5x5" | "hosting_Normal" | "hosting_ARAM" => "In Lobby",
                    s if s.starts_with("hosting_") => "In Lobby",
                    _ => "Online",
                },
                "dnd" => match game_status {
                    "inGame" => "In Game",
                    "championSelect" => "Champ Select",
                    _ => "In Game",
                },
                "away" => "Away",
                "mobile" => "Mobile",
                _ => "Offline",
            }
            .to_string();

            Some(FriendInfo {
                summoner_id,
                puuid,
                chat_id,
                name,
                availability,
                status_text,
            })
        })
        .collect();

    let rank = |avail: &str| -> u8 {
        match avail {
            "chat" => 0,
            "away" => 1,
            "dnd" => 2,
            "mobile" => 3,
            _ => 4,
        }
    };

    friends.sort_by(|a, b| {
        rank(&a.availability)
            .cmp(&rank(&b.availability))
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    friends.truncate(120);
    friends
}

pub fn parse_lobby(
    val: &Value,
    local_summoner_id: i64,
    friends: &[FriendInfo],
    queues: &[GameQueueInfo],
) -> Option<LobbyState> {
    let game_cfg = val.get("gameConfig")?;
    let queue_id = game_cfg.get("queueId").and_then(Value::as_i64).unwrap_or(0);
    if queue_id <= 0 {
        return None;
    }

    let matched_queue = queues.iter().find(|q| q.id == queue_id);
    let queue_name = matched_queue
        .map(|q| q.name.clone())
        .unwrap_or_else(|| format!("Queue #{queue_id}"));
    let has_role_select = game_cfg
        .get("showPositionSelector")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| matched_queue.map(|q| q.has_role_select).unwrap_or(false));
    let max_party_size = game_cfg
        .get("maxLobbySize")
        .and_then(Value::as_i64)
        .unwrap_or_else(|| matched_queue.map(|q| q.max_party_size as i64).unwrap_or(5))
        as i32;

    let can_start_activity = val
        .get("canStartActivity")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let local_member = val.get("localMember");
    let local_id = local_member
        .and_then(|m| m.get("summonerId"))
        .and_then(Value::as_i64)
        .unwrap_or(local_summoner_id);
    let is_leader = local_member
        .and_then(|m| m.get("isLeader"))
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let members: Vec<LobbyMember> = val
        .get("members")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|m| {
                    let sid = m.get("summonerId").and_then(Value::as_i64).unwrap_or(0);
                    let puuid = m
                        .get("puuid")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let raw_name = m
                        .get("summonerName")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(ToString::to_string)
                        .or_else(|| {
                            friends
                                .iter()
                                .find(|f| f.summoner_id == sid)
                                .map(|f| f.name.clone())
                        })
                        .unwrap_or_else(|| {
                            if sid == local_id {
                                "You".to_string()
                            } else {
                                format!("Player #{sid}")
                            }
                        });

                    LobbyMember {
                        summoner_id: sid,
                        puuid,
                        summoner_name: raw_name,
                        is_leader: m.get("isLeader").and_then(Value::as_bool).unwrap_or(false),
                        is_local: sid == local_id,
                        ready: m.get("ready").and_then(Value::as_bool).unwrap_or(true),
                        first_position: m
                            .get("firstPositionPreference")
                            .and_then(Value::as_str)
                            .unwrap_or("UNSELECTED")
                            .to_string(),
                        second_position: m
                            .get("secondPositionPreference")
                            .and_then(Value::as_str)
                            .unwrap_or("UNSELECTED")
                            .to_string(),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let invitations: Vec<LobbyInvitation> = val
        .get("invitations")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|inv| {
                    let to_sid = inv.get("toSummonerId").and_then(Value::as_i64)?;
                    let state = inv
                        .get("state")
                        .and_then(Value::as_str)
                        .unwrap_or("Pending")
                        .to_string();
                    let invitation_id = inv
                        .get("invitationId")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let to_name = friends
                        .iter()
                        .find(|f| f.summoner_id == to_sid)
                        .map(|f| f.name.clone())
                        .unwrap_or_else(|| format!("Summoner #{to_sid}"));

                    Some(LobbyInvitation {
                        invitation_id,
                        to_summoner_id: to_sid,
                        to_summoner_name: to_name,
                        state,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Some(LobbyState {
        queue_id,
        queue_name,
        can_start_activity,
        is_leader,
        has_role_select,
        max_party_size,
        members,
        invitations,
    })
}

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

    let bench_enabled = val
        .get("benchEnabled")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let rerolls_remaining = val
        .get("rerollsRemaining")
        .and_then(Value::as_i64)
        .unwrap_or(0) as i32;
    let bench_champions: Vec<i64> = val
        .get("benchChampions")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    item.get("championId")
                        .and_then(Value::as_i64)
                        .or_else(|| item.as_i64())
                })
                .filter(|&id| id > 0)
                .collect()
        })
        .unwrap_or_default();
    let trades: Vec<TradeOffer> = val
        .get("trades")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|t| {
                    let id = t.get("id").and_then(Value::as_i64)?;
                    let cell_id = t.get("cellId").and_then(Value::as_i64)?;
                    let state = t
                        .get("state")
                        .and_then(Value::as_str)
                        .unwrap_or("INVALID")
                        .to_string();
                    Some(TradeOffer { id, cell_id, state })
                })
                .collect()
        })
        .unwrap_or_default();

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
                                || (champion_id > 0 && (phase == "FINALIZATION" || bench_enabled)),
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
        bench_enabled,
        rerolls_remaining,
        bench_champions,
        trades,
    })
}
