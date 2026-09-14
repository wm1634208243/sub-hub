use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use scrypt::{scrypt, Params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub const CONFIG_BUNDLE_SCHEMA_VERSION: u64 = 1;
const MAX_DERIVED_KEY_CACHE_ENTRIES: usize = 2_048;

type DerivedKeyCache = HashMap<(String, String), [u8; 32]>;

fn derived_key_cache() -> &'static Mutex<DerivedKeyCache> {
    static CACHE: OnceLock<Mutex<DerivedKeyCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EncryptedBundle {
    pub schema_version: u64,
    #[serde(rename = "_encrypted")]
    pub encrypted: bool,
    pub algorithm: String,
    pub iv: String,
    #[serde(rename = "authTag")]
    pub auth_tag: String,
    pub payload: String,
}

pub fn derive_user_key(user_secret: &str, username: &str) -> Result<[u8; 32], String> {
    let uname = username.trim().to_lowercase();
    let cache_key = (uname.clone(), user_secret.to_string());
    if let Some(key) = derived_key_cache()
        .lock()
        .map_err(|_| "配置密钥缓存锁已损坏".to_string())?
        .get(&cache_key)
        .copied()
    {
        return Ok(key);
    }
    let salt = format!("subhub_zk_tenant_{}_v1", uname);
    let mut key = [0u8; 32];
    // Node.js scrypt defaults: N=16384 (log_n=14), r=8, p=1
    let params = Params::new(14, 8, 1, 32).map_err(|e| format!("Invalid scrypt params: {}", e))?;
    scrypt(user_secret.as_bytes(), salt.as_bytes(), &params, &mut key)
        .map_err(|e| format!("scrypt key derivation error: {:?}", e))?;
    let mut cache = derived_key_cache()
        .lock()
        .map_err(|_| "配置密钥缓存锁已损坏".to_string())?;
    if cache.len() >= MAX_DERIVED_KEY_CACHE_ENTRIES {
        cache.clear();
    }
    cache.insert(cache_key, key);
    Ok(key)
}

pub fn decrypt_user_config_bundle(
    bundle_json: &serde_json::Value,
    user_secret: &str,
    username: &str,
) -> Result<serde_json::Value, String> {
    let bundle: EncryptedBundle = serde_json::from_value(bundle_json.clone())
        .map_err(|error| format!("配置加密封装不是当前格式: {error}"))?;
    if bundle.schema_version != CONFIG_BUNDLE_SCHEMA_VERSION {
        return Err(format!(
            "配置加密封装 schemaVersion {} 不受支持，当前仅接受 {}",
            bundle.schema_version, CONFIG_BUNDLE_SCHEMA_VERSION
        ));
    }
    if !bundle.encrypted || bundle.algorithm != "aes-256-gcm" {
        return Err("配置文件不是受支持的 AES-256-GCM 加密封装".to_string());
    }

    let iv_bytes = hex::decode(&bundle.iv).map_err(|e| format!("Invalid iv hex: {e}"))?;
    let tag_bytes = hex::decode(&bundle.auth_tag).map_err(|e| format!("Invalid tag hex: {e}"))?;
    let mut payload_bytes =
        hex::decode(&bundle.payload).map_err(|e| format!("Invalid payload hex: {e}"))?;

    if iv_bytes.len() != 12 || tag_bytes.len() != 16 {
        return Err("Invalid IV or AuthTag length".into());
    }

    let key = derive_user_key(user_secret, username)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("AES init error: {:?}", e))?;
    let nonce = Nonce::from_slice(&iv_bytes);

    payload_bytes.extend_from_slice(&tag_bytes);

    let decrypted = cipher
        .decrypt(nonce, payload_bytes.as_ref())
        .map_err(|e| format!("AES-256-GCM decryption failed: {:?}", e))?;

    let decrypted_str = String::from_utf8(decrypted).map_err(|e| format!("Invalid UTF-8: {e}"))?;
    serde_json::from_str(&decrypted_str).map_err(|e| format!("JSON parse error: {e}"))
}

pub fn encrypt_user_config_bundle(
    config_json: &serde_json::Value,
    user_secret: &str,
    username: &str,
) -> Result<serde_json::Value, String> {
    use rand::RngCore;

    let key = derive_user_key(user_secret, username)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("AES init error: {:?}", e))?;

    let mut iv = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut iv);
    let nonce = Nonce::from_slice(&iv);

    let plaintext =
        serde_json::to_string(config_json).map_err(|e| format!("JSON serialize error: {}", e))?;
    let ciphertext_with_tag = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| format!("AES encrypt error: {:?}", e))?;

    if ciphertext_with_tag.len() < 16 {
        return Err("Ciphertext too short".into());
    }

    let split_idx = ciphertext_with_tag.len() - 16;
    let payload = &ciphertext_with_tag[..split_idx];
    let tag = &ciphertext_with_tag[split_idx..];

    serde_json::to_value(EncryptedBundle {
        schema_version: CONFIG_BUNDLE_SCHEMA_VERSION,
        encrypted: true,
        algorithm: "aes-256-gcm".to_string(),
        iv: hex::encode(iv),
        auth_tag: hex::encode(tag),
        payload: hex::encode(payload),
    })
    .map_err(|error| format!("加密封装序列化失败: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crypto_round_trip() {
        let original_json = serde_json::json!({
            "subscriptions": [
                {
                    "id": "sub-1",
                    "name": "My Node Sub",
                    "url": "https://example.com/sub",
                    "enabled": true
                }
            ],
            "subscriptionToken": "secret-token-123456"
        });

        let secret = "$2b$10$vNqjA8.2d38e..dummyhash";
        let username = "admin";

        let encrypted = encrypt_user_config_bundle(&original_json, secret, username)
            .expect("Encryption should succeed");
        assert_eq!(encrypted["schemaVersion"], CONFIG_BUNDLE_SCHEMA_VERSION);
        assert_eq!(encrypted["_encrypted"], true);
        assert_eq!(encrypted["algorithm"], "aes-256-gcm");
        assert!(encrypted["iv"].as_str().is_some());
        assert!(encrypted["authTag"].as_str().is_some());
        assert!(encrypted["payload"].as_str().is_some());

        let decrypted = decrypt_user_config_bundle(&encrypted, secret, username)
            .expect("Decryption should succeed");
        assert_eq!(decrypted, original_json);

        // Wrong secret should fail decryption
        let wrong_secret = "wrong-password-hash";
        assert!(decrypt_user_config_bundle(&encrypted, wrong_secret, username).is_err());
    }

    #[test]
    fn rejects_plaintext_and_unknown_bundle_versions() {
        let plaintext = serde_json::json!({ "schemaVersion": 1, "revision": 0 });
        assert!(decrypt_user_config_bundle(&plaintext, "secret", "admin").is_err());

        let mut encrypted =
            encrypt_user_config_bundle(&plaintext, "secret", "admin").expect("encrypt");
        encrypted["schemaVersion"] = serde_json::json!(0);
        assert!(decrypt_user_config_bundle(&encrypted, "secret", "admin").is_err());
    }
}
