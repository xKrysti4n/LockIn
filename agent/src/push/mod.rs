use crate::config::{data_dir, save_json};
use crate::state::{AppState, GamePhase};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes128Gcm, Nonce};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hkdf::Hkdf;
use p256::ecdh::EphemeralSecret;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::elliptic_curve::sec1::ToEncodedPoint;
use p256::{PublicKey, SecretKey};
use rand::RngCore;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::Sha256;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::{watch, RwLock};
use tracing::{debug, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VapidKeysFile {
    pub private_key_b64: String,
    pub public_key_b64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushSubscriptionKeys {
    pub p256dh: String,
    pub auth: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushSubscription {
    pub endpoint: String,
    pub keys: PushSubscriptionKeys,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushNotificationPayload {
    pub title: String,
    pub body: String,
    pub tag: String,
    pub url: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushDispatchReport {
    pub sent: usize,
    pub failed: usize,
    pub total_subscriptions: usize,
    pub errors: Vec<String>,
}

#[derive(Clone)]
pub struct PushManager {
    signing_key: Arc<SigningKey>,
    public_key_b64: String,
    subs_path: PathBuf,
    subscriptions: Arc<RwLock<Vec<PushSubscription>>>,
    http: reqwest::Client,
}

impl PushManager {
    pub fn load_or_create() -> Self {
        let dir = data_dir();
        let vapid_path = dir.join("vapid.json");
        let subs_path = dir.join("subscriptions.json");

        let (signing_key, public_key_b64) = load_or_generate_vapid(&vapid_path);
        let subs: Vec<PushSubscription> = fs::read_to_string(&subs_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        info!(
            subscriptions = subs.len(),
            "Initialized Web Push (VAPID) manager"
        );

        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .build()
            .unwrap_or_default();

        Self {
            signing_key: Arc::new(signing_key),
            public_key_b64,
            subs_path,
            subscriptions: Arc::new(RwLock::new(subs)),
            http,
        }
    }

    pub fn public_key_b64(&self) -> &str {
        &self.public_key_b64
    }

    pub async fn subscription_count(&self) -> usize {
        self.subscriptions.read().await.len()
    }

    pub async fn subscribe(&self, sub: PushSubscription) -> Result<usize, String> {
        // Validate subscriber keys up front
        decode_subscriber_keys(&sub)?;

        let mut guard = self.subscriptions.write().await;
        if let Some(existing) = guard.iter_mut().find(|s| s.endpoint == sub.endpoint) {
            *existing = sub;
        } else {
            guard.push(sub);
        }
        let count = guard.len();
        let _ = save_json(&self.subs_path, &*guard);
        info!(subscriptions = count, "Registered Web Push subscription");
        Ok(count)
    }

    pub async fn unsubscribe(&self, endpoint: &str) -> usize {
        let mut guard = self.subscriptions.write().await;
        guard.retain(|s| s.endpoint != endpoint);
        let count = guard.len();
        let _ = save_json(&self.subs_path, &*guard);
        info!(subscriptions = count, "Removed Web Push subscription");
        count
    }

    pub async fn send_to_all(&self, payload: &PushNotificationPayload) -> PushDispatchReport {
        let subs = self.subscriptions.read().await.clone();
        if subs.is_empty() {
            return PushDispatchReport {
                sent: 0,
                failed: 0,
                total_subscriptions: 0,
                errors: Vec::new(),
            };
        }

        let plaintext = serde_json::to_vec(payload).unwrap_or_default();
        let mut sent = 0usize;
        let mut failed = 0usize;
        let mut errors = Vec::new();
        let mut expired_endpoints = Vec::new();

        for sub in &subs {
            match self.send_one(sub, &plaintext).await {
                Ok(()) => sent += 1,
                Err(SendError::Expired) => {
                    failed += 1;
                    expired_endpoints.push(sub.endpoint.clone());
                }
                Err(SendError::Other(msg)) => {
                    failed += 1;
                    warn!("Web Push delivery failed: {msg}");
                    errors.push(msg);
                }
            }
        }

        if !expired_endpoints.is_empty() {
            let mut guard = self.subscriptions.write().await;
            guard.retain(|s| !expired_endpoints.contains(&s.endpoint));
            let _ = save_json(&self.subs_path, &*guard);
        }

        let total_subscriptions = self.subscriptions.read().await.len();
        PushDispatchReport {
            sent,
            failed,
            total_subscriptions,
            errors,
        }
    }

    async fn send_one(&self, sub: &PushSubscription, plaintext: &[u8]) -> Result<(), SendError> {
        let parsed_url = Url::parse(&sub.endpoint)
            .map_err(|e| SendError::Other(format!("invalid push endpoint: {e}")))?;
        let origin = parsed_url.origin().ascii_serialization();

        let jwt = build_vapid_jwt(&self.signing_key, &origin)
            .map_err(|e| SendError::Other(format!("vapid jwt error: {e}")))?;
        let auth_header = format!("vapid t={jwt}, k={}", self.public_key_b64);

        let (ua_pub, auth_secret) =
            decode_subscriber_keys(sub).map_err(SendError::Other)?;
        let encrypted_body = encrypt_aes128gcm(&ua_pub, &auth_secret, plaintext)
            .map_err(SendError::Other)?;

        let resp = self
            .http
            .post(&sub.endpoint)
            .header("Authorization", auth_header)
            .header("TTL", "60")
            .header("Urgency", "high")
            .header("Content-Encoding", "aes128gcm")
            .header("Content-Type", "application/octet-stream")
            .body(encrypted_body)
            .send()
            .await
            .map_err(|e| SendError::Other(e.to_string()))?;

        let status = resp.status();
        if status.is_success() {
            debug!(endpoint = %origin, "Delivered Web Push notification");
            return Ok(());
        }
        if status.as_u16() == 404 || status.as_u16() == 410 {
            return Err(SendError::Expired);
        }
        let body = resp.text().await.unwrap_or_default();
        Err(SendError::Other(format!(
            "push service {origin} returned {status}: {body}"
        )))
    }
}

enum SendError {
    Expired,
    Other(String),
}

fn load_or_generate_vapid(path: &PathBuf) -> (SigningKey, String) {
    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(saved) = serde_json::from_str::<VapidKeysFile>(&raw) {
            if let Ok(priv_bytes) = URL_SAFE_NO_PAD.decode(&saved.private_key_b64) {
                if let Ok(signing) = SigningKey::from_slice(&priv_bytes) {
                    return (signing, saved.public_key_b64);
                }
            }
        }
    }

    let secret = SecretKey::random(&mut rand::thread_rng());
    let signing = SigningKey::from(&secret);
    let pub_point = secret.public_key().to_encoded_point(false);
    let public_key_b64 = URL_SAFE_NO_PAD.encode(pub_point.as_bytes());
    let private_key_b64 = URL_SAFE_NO_PAD.encode(secret.to_bytes());

    let file = VapidKeysFile {
        private_key_b64,
        public_key_b64: public_key_b64.clone(),
    };
    let _ = save_json(path, &file);
    (signing, public_key_b64)
}

fn decode_subscriber_keys(sub: &PushSubscription) -> Result<(PublicKey, Vec<u8>), String> {
    let p256dh_bytes = decode_b64_any(&sub.keys.p256dh)
        .map_err(|e| format!("invalid p256dh key: {e}"))?;
    let auth_bytes = decode_b64_any(&sub.keys.auth)
        .map_err(|e| format!("invalid auth secret: {e}"))?;
    if auth_bytes.len() != 16 {
        return Err(format!(
            "expected 16-byte auth secret, got {}",
            auth_bytes.len()
        ));
    }
    let ua_pub = PublicKey::from_sec1_bytes(&p256dh_bytes)
        .map_err(|e| format!("invalid P-256 public key: {e}"))?;
    Ok((ua_pub, auth_bytes))
}

fn decode_b64_any(raw: &str) -> Result<Vec<u8>, String> {
    let trimmed = raw.trim().trim_end_matches('=');
    URL_SAFE_NO_PAD
        .decode(trimmed)
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(trimmed))
        .map_err(|e| e.to_string())
}

/// Builds an RFC 8292 VAPID ES256 JWT.
pub fn build_vapid_jwt(signing_key: &SigningKey, audience: &str) -> Result<String, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let exp = now + 12 * 3600;

    let header = URL_SAFE_NO_PAD.encode(r#"{"typ":"JWT","alg":"ES256"}"#);
    let claims = json!({
        "aud": audience,
        "exp": exp,
        "sub": "mailto:lockin@localhost"
    });
    let claims_b64 = URL_SAFE_NO_PAD.encode(claims.to_string());
    let signing_input = format!("{header}.{claims_b64}");

    let signature: Signature = signing_key.sign(signing_input.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(signature.to_bytes());
    Ok(format!("{signing_input}.{sig_b64}"))
}

/// Encrypts payload per RFC 8291 (`Content-Encoding: aes128gcm`) & RFC 8188.
pub fn encrypt_aes128gcm(
    ua_public: &PublicKey,
    auth_secret: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    let as_secret = EphemeralSecret::random(&mut rand::thread_rng());
    let as_public = as_secret.public_key();

    let mut salt = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);

    let shared = as_secret.diffie_hellman(ua_public);
    let ua_pub_bytes = ua_public.to_encoded_point(false);
    let as_pub_bytes = as_public.to_encoded_point(false);

    // RFC 8291 Section 3.3: IKM derivation
    let mut key_info = Vec::with_capacity(14 + 65 + 65);
    key_info.extend_from_slice(b"WebPush: info\0");
    key_info.extend_from_slice(ua_pub_bytes.as_bytes());
    key_info.extend_from_slice(as_pub_bytes.as_bytes());

    let hk_ikm = Hkdf::<Sha256>::new(Some(auth_secret), shared.raw_secret_bytes());
    let mut ikm = [0u8; 32];
    hk_ikm
        .expand(&key_info, &mut ikm)
        .map_err(|_| "hkdf ikm expand failed".to_string())?;

    // RFC 8188 Section 2.2: CEK & Nonce derivation
    let hk_cek = Hkdf::<Sha256>::new(Some(&salt), &ikm);
    let mut cek = [0u8; 16];
    hk_cek
        .expand(b"Content-Encoding: aes128gcm\0", &mut cek)
        .map_err(|_| "hkdf cek expand failed".to_string())?;

    let mut nonce_bytes = [0u8; 12];
    hk_cek
        .expand(b"Content-Encoding: nonce\0", &mut nonce_bytes)
        .map_err(|_| "hkdf nonce expand failed".to_string())?;

    // Final record delimiter 0x02 (RFC 8188)
    let mut padded = Vec::with_capacity(plaintext.len() + 1);
    padded.extend_from_slice(plaintext);
    padded.push(0x02);

    let cipher = Aes128Gcm::new_from_slice(&cek).map_err(|e| e.to_string())?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), padded.as_ref())
        .map_err(|_| "aes128gcm encryption failed".to_string())?;

    // Content coding header: salt(16) || rs(4) || idlen(1) || keyid(65) || ciphertext
    let as_raw = as_pub_bytes.as_bytes();
    let mut out = Vec::with_capacity(16 + 4 + 1 + as_raw.len() + ciphertext.len());
    out.extend_from_slice(&salt);
    out.extend_from_slice(&4096u32.to_be_bytes());
    out.push(as_raw.len() as u8);
    out.extend_from_slice(as_raw);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Spawns a background watcher that dispatches Web Push alerts on Ready Check & active Champ Select turns.
pub fn spawn_push_watcher(mut state_rx: watch::Receiver<AppState>, push: PushManager) {
    tokio::spawn(async move {
        let mut prev_phase = GamePhase::None;
        let mut last_notified_action_id: Option<i64> = None;
        let mut seen_invites: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut seen_messages: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut chat_primed = false;

        while state_rx.changed().await.is_ok() {
            let snapshot = state_rx.borrow_and_update().clone();
            if !snapshot.lcu_connected {
                prev_phase = GamePhase::None;
                last_notified_action_id = None;
                continue;
            }

            // 1. Ready Check popped!
            if snapshot.phase == GamePhase::ReadyCheck && prev_phase != GamePhase::ReadyCheck {
                if push.subscription_count().await > 0 {
                    let push_clone = push.clone();
                    tokio::spawn(async move {
                        let _ = push_clone
                            .send_to_all(&PushNotificationPayload {
                                title: "Match Found — Ready Check!".into(),
                                body: "Tap to Accept before the timer expires.".into(),
                                tag: "lockin-ready-check".into(),
                                url: "/".into(),
                                kind: "ready_check".into(),
                            })
                            .await;
                    });
                }
            }

            // 2. Your turn in Champ Select (Ban or Pick)!
            if snapshot.phase == GamePhase::ChampSelect {
                if let Some(ref cs) = snapshot.champ_select {
                    if let Some(ref act) = cs.local_action {
                        if act.is_in_progress
                            && !act.completed
                            && last_notified_action_id != Some(act.id)
                        {
                            last_notified_action_id = Some(act.id);
                            if push.subscription_count().await > 0 {
                                let is_ban = act.action_type == "ban";
                                let push_clone = push.clone();
                                tokio::spawn(async move {
                                    let _ = push_clone
                                        .send_to_all(&PushNotificationPayload {
                                            title: if is_ban {
                                                "Your Turn to Ban!".into()
                                            } else {
                                                "Your Turn to Pick!".into()
                                            },
                                            body: if is_ban {
                                                "Open LockIn to ban a champion.".into()
                                            } else {
                                                "Open LockIn to lock in your champion.".into()
                                            },
                                            tag: "lockin-champ-select".into(),
                                            url: "/".into(),
                                            kind: "champ_select".into(),
                                        })
                                        .await;
                                });
                            }
                        }
                    }
                }
            } else {
                last_notified_action_id = None;
            }

            // 3. Lobby invite from a friend
            for inv in &snapshot.received_invites {
                if seen_invites.insert(inv.invitation_id.clone())
                    && push.subscription_count().await > 0
                {
                    let push_clone = push.clone();
                    let payload = PushNotificationPayload {
                        title: format!("{} invited you", inv.from_name),
                        body: format!("{} - tap to accept", inv.queue_name),
                        tag: "lockin-invite".into(),
                        url: "/".into(),
                        kind: "invite".into(),
                    };
                    tokio::spawn(async move {
                        let _ = push_clone.send_to_all(&payload).await;
                    });
                }
            }

            // 4. New incoming chat messages (skip history present at startup)
            for conv in &snapshot.chats {
                for msg in &conv.messages {
                    let is_new = seen_messages.insert(format!("{}|{}", conv.id, msg.id));
                    if is_new && chat_primed && !msg.from_me && conv.unread_count > 0 {
                        if push.subscription_count().await > 0 {
                            let push_clone = push.clone();
                            let body: String = msg.body.chars().take(140).collect();
                            let payload = PushNotificationPayload {
                                title: conv.name.clone(),
                                body,
                                tag: format!("lockin-chat-{}", conv.id),
                                url: "/".into(),
                                kind: "chat".into(),
                            };
                            tokio::spawn(async move {
                                let _ = push_clone.send_to_all(&payload).await;
                            });
                        }
                    }
                }
            }
            chat_primed = true;

            prev_phase = snapshot.phase;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdh::diffie_hellman;

    #[test]
    fn rfc8291_encrypt_decrypt_roundtrip() {
        let ua_secret = SecretKey::random(&mut rand::thread_rng());
        let ua_pub = ua_secret.public_key();
        let auth_secret = [0x42u8; 16];
        let message = br#"{"title":"Match Found","body":"Accept now!"}"#;

        let encrypted = encrypt_aes128gcm(&ua_pub, &auth_secret, message).expect("encrypt");
        assert!(encrypted.len() > 86);

        // Parse header
        let salt = &encrypted[0..16];
        let rs = u32::from_be_bytes(encrypted[16..20].try_into().unwrap());
        assert_eq!(rs, 4096);
        let idlen = encrypted[20] as usize;
        assert_eq!(idlen, 65);
        let as_pub_bytes = &encrypted[21..21 + idlen];
        let ciphertext = &encrypted[21 + idlen..];

        let as_pub = PublicKey::from_sec1_bytes(as_pub_bytes).expect("as_pub");
        let shared = diffie_hellman(ua_secret.to_nonzero_scalar(), as_pub.as_affine());

        let mut key_info = Vec::new();
        key_info.extend_from_slice(b"WebPush: info\0");
        key_info.extend_from_slice(ua_pub.to_encoded_point(false).as_bytes());
        key_info.extend_from_slice(as_pub_bytes);

        let hk_ikm = Hkdf::<Sha256>::new(Some(&auth_secret), shared.raw_secret_bytes());
        let mut ikm = [0u8; 32];
        hk_ikm.expand(&key_info, &mut ikm).unwrap();

        let hk_cek = Hkdf::<Sha256>::new(Some(salt), &ikm);
        let mut cek = [0u8; 16];
        hk_cek
            .expand(b"Content-Encoding: aes128gcm\0", &mut cek)
            .unwrap();
        let mut nonce = [0u8; 12];
        hk_cek
            .expand(b"Content-Encoding: nonce\0", &mut nonce)
            .unwrap();

        let cipher = Aes128Gcm::new_from_slice(&cek).unwrap();
        let decrypted = cipher
            .decrypt(Nonce::from_slice(&nonce), ciphertext)
            .expect("decrypt");
        assert_eq!(decrypted.last(), Some(&0x02));
        assert_eq!(&decrypted[..decrypted.len() - 1], message);
    }

    #[test]
    fn builds_valid_vapid_jwt_shape() {
        let secret = SecretKey::random(&mut rand::thread_rng());
        let signing = SigningKey::from(&secret);
        let jwt = build_vapid_jwt(&signing, "https://fcm.googleapis.com").expect("jwt");
        let parts: Vec<&str> = jwt.split('.').collect();
        assert_eq!(parts.len(), 3);
        let sig_bytes = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
        assert_eq!(sig_bytes.len(), 64);
    }
}
