use serde::{Deserialize, Serialize};

pub const USERS_SCHEMA_VERSION: u64 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UsersDocument {
    pub schema_version: u64,
    pub users: Vec<User>,
}

impl UsersDocument {
    pub fn new(users: Vec<User>) -> Self {
        Self {
            schema_version: USERS_SCHEMA_VERSION,
            users,
        }
    }

    pub fn into_current_users(self) -> Result<Vec<User>, String> {
        if self.schema_version != USERS_SCHEMA_VERSION {
            return Err(format!(
                "用户文件 schemaVersion {} 不受支持，当前仅接受 {}",
                self.schema_version, USERS_SCHEMA_VERSION
            ));
        }
        Ok(self.users)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct User {
    pub username: String,
    pub password_hash: String,
    pub role: String, // "admin" or "user"
    pub created_at: Option<String>,
    pub disabled: Option<bool>,
    pub disabled_until: Option<String>,
    pub disabled_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicUserView {
    pub username: String,
    pub role: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub disabled_until: Option<String>,
    #[serde(default)]
    pub disabled_reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unversioned_users_file() {
        assert!(serde_json::from_value::<UsersDocument>(serde_json::json!([])).is_err());
        assert!(
            serde_json::from_value::<UsersDocument>(serde_json::json!({ "users": [] })).is_err()
        );
    }
}
