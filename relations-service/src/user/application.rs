use crate::DbError;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) enum UserType {
    Normal,
    Celebrity,
}

impl UserType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Celebrity => "Celebrity",
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct User {
    pub user_id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub user_type: UserType,
}

impl User {
    pub fn is_valid(&self) -> bool {
        !self.name.trim().is_empty()
            && !self.user_id.is_empty()
            && self
                .user_id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    }
}

#[async_trait::async_trait]
pub(crate) trait UserStore: Send + Sync {
    async fn insert_if_absent(&self, user: &User) -> Result<bool, DbError>;
    async fn exists(&self, user_id: &str) -> Result<bool, DbError>;
}
