use base64ct::{Base64UrlUnpadded, Encoding};
use chrono::Duration;
use ed25519_compact::KeyPair;
use jwt_compact::{alg::Ed25519, prelude::*};
use serde::Serialize;

use crate::domain::Client;

pub trait Clients: Send + Sync {
    fn find(&self, id: &str) -> Option<&Client>;
}

pub struct Auth {
    clients: Box<dyn Clients>,
    keys: KeyPair,
    pub public_key: String,
}

#[derive(Debug, thiserror::Error)]
pub enum IssueError {
    #[error("invalid client credentials")]
    InvalidClient,
    #[error("failed to issue token")]
    Signing(#[from] jwt_compact::CreationError),
}

#[derive(Serialize)]
struct Subject<'a> {
    sub: &'a str,
}

pub const LIFETIME: Duration = Duration::minutes(5);

impl Auth {
    pub fn new(clients: impl Clients + 'static) -> Self {
        let keys = KeyPair::generate();
        let public_key = Base64UrlUnpadded::encode_string(keys.pk.as_ref());
        Self {
            clients: Box::new(clients),
            keys,
            public_key,
        }
    }

    pub fn issue(&self, id: &str, secret: &str) -> Result<String, IssueError> {
        let client = self
            .clients
            .find(id)
            .filter(|client| client.authenticates(secret))
            .ok_or(IssueError::InvalidClient)?;
        let claims = Claims::new(Subject { sub: &client.id })
            .set_duration_and_issuance(&TimeOptions::default(), LIFETIME);
        let header = Header::empty().with_key_id(&self.public_key);
        Ed25519
            .token(&header, &claims, &self.keys.sk)
            .map_err(IssueError::Signing)
    }
}
