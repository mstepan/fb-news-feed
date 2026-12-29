use std::{env, io};

use crate::{application::Clients, domain::Client};

pub struct InMemoryClients(pub Option<Client>);

impl InMemoryClients {
    pub fn from_env() -> io::Result<Self> {
        match (env::var("AUTH_CLIENT_ID"), env::var("AUTH_CLIENT_SECRET")) {
            (Ok(id), Ok(secret)) if !id.trim().is_empty() && !secret.trim().is_empty() => {
                Ok(Self(Some(Client { id, secret })))
            }
            (Err(env::VarError::NotPresent), Err(env::VarError::NotPresent)) => Ok(Self(None)),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Set both AUTH_CLIENT_ID and AUTH_CLIENT_SECRET to nonempty values",
            )),
        }
    }
}

impl Clients for InMemoryClients {
    fn find(&self, id: &str) -> Option<&Client> {
        self.0.as_ref().filter(|client| client.id == id)
    }
}
