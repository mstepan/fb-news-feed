use std::env;

use crate::{application::Clients, domain::Client};

#[derive(Debug, thiserror::Error)]
#[error("Set both AUTH_CLIENT_ID and AUTH_CLIENT_SECRET to nonempty values")]
pub struct ConfigError;

pub struct InMemoryClients(pub Option<Client>);

impl InMemoryClients {
    pub fn from_env() -> Result<Self, ConfigError> {
        match (env::var("AUTH_CLIENT_ID"), env::var("AUTH_CLIENT_SECRET")) {
            (Ok(id), Ok(secret)) if !id.trim().is_empty() && !secret.trim().is_empty() => {
                Ok(Self(Some(Client { id, secret })))
            }
            (Err(env::VarError::NotPresent), Err(env::VarError::NotPresent)) => Ok(Self(None)),
            _ => Err(ConfigError),
        }
    }
}

impl Clients for InMemoryClients {
    fn find(&self, id: &str) -> Option<&Client> {
        self.0.as_ref().filter(|client| client.id == id)
    }
}
