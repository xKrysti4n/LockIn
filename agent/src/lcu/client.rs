use crate::lcu::discovery::LcuCredentials;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde_json::{json, Value};
use std::time::Duration;

/// Percent-encode a single URL path segment (keeps unreserved chars and `@`, which LCU chat ids use).
pub fn encode_path_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'@' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[derive(Clone)]
pub struct LcuRestClient {
    base_url: String,
    auth_header: String,
    http: reqwest::Client,
}

impl LcuRestClient {
    pub fn new(creds: &LcuCredentials) -> Result<Self, String> {
        let auth_raw = format!("riot:{}", creds.password);
        let auth_header = format!("Basic {}", STANDARD.encode(auth_raw));

        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&auth_header).map_err(|e| e.to_string())?,
        );

        // LCU runs locally on 127.0.0.1 with Riot's self-signed certificate.
        let http = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .default_headers(headers)
            .timeout(Duration::from_secs(5))
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Self {
            base_url: format!("https://127.0.0.1:{}", creds.port),
            auth_header,
            http,
        })
    }

    pub fn auth_header(&self) -> &str {
        &self.auth_header
    }

    pub async fn get_json(&self, path: &str) -> Result<Value, String> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !resp.status().is_success() {
            return Err(format!("LCU GET {path} returned {}", resp.status()));
        }

        resp.json::<Value>().await.map_err(|e| e.to_string())
    }

    pub async fn post_empty(&self, path: &str) -> Result<(), String> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self
            .http
            .post(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("LCU POST {path} failed ({status}): {text}"));
        }
        Ok(())
    }

    pub async fn post_json(&self, path: &str, body: Value) -> Result<Value, String> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("LCU POST {path} failed ({status}): {text}"));
        }

        Ok(resp.json::<Value>().await.unwrap_or(Value::Null))
    }

    pub async fn delete_path(&self, path: &str) -> Result<(), String> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self
            .http
            .delete(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("LCU DELETE {path} failed ({status}): {text}"));
        }
        Ok(())
    }

    pub async fn patch_json(&self, path: &str, body: Value) -> Result<(), String> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self
            .http
            .patch(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("LCU PATCH {path} failed ({status}): {text}"));
        }
        Ok(())
    }

    pub async fn put_json(&self, path: &str, body: Value) -> Result<(), String> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self
            .http
            .put(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("LCU PUT {path} failed ({status}): {text}"));
        }
        Ok(())
    }

    pub async fn create_lobby(&self, queue_id: i64) -> Result<(), String> {
        let _ = self
            .post_json("/lol-lobby/v2/lobby", json!({ "queueId": queue_id }))
            .await?;
        Ok(())
    }

    pub async fn leave_lobby(&self) -> Result<(), String> {
        self.delete_path("/lol-lobby/v2/lobby").await
    }

    pub async fn set_position_preferences(
        &self,
        first_preference: &str,
        second_preference: &str,
    ) -> Result<(), String> {
        self.put_json(
            "/lol-lobby/v2/lobby/members/localMember/position-preferences",
            json!({
                "firstPreference": first_preference,
                "secondPreference": second_preference
            }),
        )
        .await
    }

    pub async fn invite_to_lobby(&self, summoner_id: i64) -> Result<(), String> {
        let _ = self
            .post_json(
                "/lol-lobby/v2/lobby/invitations",
                json!([{ "toSummonerId": summoner_id }]),
            )
            .await?;
        Ok(())
    }

    pub async fn accept_received_invite(&self, invitation_id: &str) -> Result<(), String> {
        self.post_empty(&format!(
            "/lol-lobby/v2/received-invitations/{}/accept",
            encode_path_segment(invitation_id)
        ))
        .await
    }

    pub async fn decline_received_invite(&self, invitation_id: &str) -> Result<(), String> {
        self.post_empty(&format!(
            "/lol-lobby/v2/received-invitations/{}/decline",
            encode_path_segment(invitation_id)
        ))
        .await
    }

    /// Ensure a 1:1 chat conversation exists with the given friend chat id (pid).
    pub async fn open_conversation(&self, chat_id: &str) -> Result<(), String> {
        let _ = self
            .post_json(
                "/lol-chat/v1/conversations",
                json!({ "id": chat_id, "type": "chat" }),
            )
            .await?;
        Ok(())
    }

    pub async fn get_conversation_messages(&self, chat_id: &str) -> Result<Value, String> {
        self.get_json(&format!(
            "/lol-chat/v1/conversations/{}/messages",
            encode_path_segment(chat_id)
        ))
        .await
    }

    pub async fn send_chat_message(&self, chat_id: &str, body: &str) -> Result<Value, String> {
        self.post_json(
            &format!(
                "/lol-chat/v1/conversations/{}/messages",
                encode_path_segment(chat_id)
            ),
            json!({ "body": body, "type": "chat" }),
        )
        .await
    }

    /// Best-effort: mark a conversation as read in the League Client.
    pub async fn mark_conversation_read(&self, chat_id: &str) {
        let _ = self
            .put_json(
                &format!("/lol-chat/v1/conversations/{}", encode_path_segment(chat_id)),
                json!({ "unreadMessageCount": 0 }),
            )
            .await;
    }

    pub async fn start_matchmaking(&self) -> Result<(), String> {
        self.post_empty("/lol-lobby/v2/lobby/matchmaking/search")
            .await
    }

    pub async fn cancel_matchmaking(&self) -> Result<(), String> {
        self.delete_path("/lol-lobby/v2/lobby/matchmaking/search")
            .await
    }

    pub async fn accept_ready_check(&self) -> Result<(), String> {
        self.post_empty("/lol-matchmaking/v1/ready-check/accept")
            .await
    }

    pub async fn decline_ready_check(&self) -> Result<(), String> {
        self.post_empty("/lol-matchmaking/v1/ready-check/decline")
            .await
    }

    pub async fn patch_champ_action(
        &self,
        action_id: i64,
        champion_id: i64,
        completed: bool,
    ) -> Result<(), String> {
        let path = format!("/lol-champ-select/v1/session/actions/{action_id}");
        self.patch_json(
            &path,
            json!({
                "championId": champion_id,
                "completed": completed
            }),
        )
        .await
    }

    pub async fn set_my_spells(&self, spell1_id: i64, spell2_id: i64) -> Result<(), String> {
        self.patch_json(
            "/lol-champ-select/v1/session/my-selection",
            json!({
                "spell1Id": spell1_id,
                "spell2Id": spell2_id
            }),
        )
        .await
    }

    pub async fn set_my_skin(&self, skin_id: i64) -> Result<(), String> {
        self.patch_json(
            "/lol-champ-select/v1/session/my-selection",
            json!({
                "selectedSkinId": skin_id
            }),
        )
        .await
    }

    pub async fn reroll_champion(&self) -> Result<(), String> {
        self.post_empty("/lol-champ-select/v1/session/my-selection/reroll")
            .await
    }

    pub async fn swap_bench_champion(&self, champion_id: i64) -> Result<(), String> {
        self.post_empty(&format!(
            "/lol-champ-select/v1/session/bench/swap/{champion_id}"
        ))
        .await
    }

    pub async fn request_trade(&self, trade_id: i64) -> Result<(), String> {
        self.post_empty(&format!(
            "/lol-champ-select/v1/session/trades/{trade_id}/request"
        ))
        .await
    }

    pub async fn accept_trade(&self, trade_id: i64) -> Result<(), String> {
        self.post_empty(&format!(
            "/lol-champ-select/v1/session/trades/{trade_id}/accept"
        ))
        .await
    }

    pub async fn decline_trade(&self, trade_id: i64) -> Result<(), String> {
        self.post_empty(&format!(
            "/lol-champ-select/v1/session/trades/{trade_id}/decline"
        ))
        .await
    }

    pub async fn cancel_trade(&self, trade_id: i64) -> Result<(), String> {
        self.post_empty(&format!(
            "/lol-champ-select/v1/session/trades/{trade_id}/cancel"
        ))
        .await
    }

    /// Creates or replaces a `LockIn:` editable rune page and selects it as active.
    pub async fn import_rune_page(
        &self,
        name: &str,
        primary_style_id: i64,
        sub_style_id: i64,
        selected_perk_ids: &[i64],
    ) -> Result<(), String> {
        let pages_val = self.get_json("/lol-perks/v1/pages").await?;
        let editable_pages: Vec<(i64, String, bool)> = pages_val
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter(|p| {
                        p.get("isDeletable")
                            .and_then(Value::as_bool)
                            .unwrap_or(false)
                            && p.get("isEditable")
                                .and_then(Value::as_bool)
                                .unwrap_or(true)
                    })
                    .filter_map(|p| {
                        let id = p.get("id")?.as_i64()?;
                        let pname = p
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let current = p.get("current").and_then(Value::as_bool).unwrap_or(false);
                        Some((id, pname, current))
                    })
                    .collect()
            })
            .unwrap_or_default();

        // Prefer replacing an existing LockIn page; otherwise replace current editable or last editable page
        let target_delete = editable_pages
            .iter()
            .find(|(_, pname, _)| pname.starts_with("LockIn:"))
            .or_else(|| editable_pages.iter().find(|(_, _, current)| *current))
            .or_else(|| editable_pages.last());

        if let Some((delete_id, _, _)) = target_delete {
            let _ = self
                .delete_path(&format!("/lol-perks/v1/pages/{delete_id}"))
                .await;
        }

        let created = self
            .post_json(
                "/lol-perks/v1/pages",
                json!({
                    "name": name,
                    "primaryStyleId": primary_style_id,
                    "subStyleId": sub_style_id,
                    "selectedPerkIds": selected_perk_ids,
                    "current": true
                }),
            )
            .await?;

        if let Some(new_id) = created.get("id").and_then(Value::as_i64) {
            let _ = self
                .http
                .put(format!("{}/lol-perks/v1/currentpage", self.base_url))
                .json(&new_id)
                .send()
                .await;
        }

        Ok(())
    }
}
