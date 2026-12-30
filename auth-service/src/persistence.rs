use std::{collections::HashMap, env};

use crate::{application::ClientRepo, domain::Client};

#[derive(Debug, thiserror::Error)]
#[error("Set both AUTH_CLIENT_ID and AUTH_CLIENT_SECRET to nonempty values")]
pub struct ConfigError;

#[derive(Default)]
pub struct InMemoryClientRepo {
    clients: HashMap<String, Client>,
}

impl InMemoryClientRepo {
    pub fn new(clients: impl IntoIterator<Item = Client>) -> Self {
        Self {
            clients: clients
                .into_iter()
                .map(|client| (client.id.clone(), client))
                .collect(),
        }
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        match (env::var("AUTH_CLIENT_ID"), env::var("AUTH_CLIENT_SECRET")) {
            (Ok(id), Ok(secret)) if !id.trim().is_empty() && !secret.trim().is_empty() => {
                Ok(Self::new([Client { id, secret }]))
            }
            (Err(env::VarError::NotPresent), Err(env::VarError::NotPresent)) => Ok(Self::default()),
            _ => Err(ConfigError),
        }
    }
}

impl ClientRepo for InMemoryClientRepo {
    fn find(&self, id: &str) -> Option<&Client> {
        self.clients.get(id)
    }
}
