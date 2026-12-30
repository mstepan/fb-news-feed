use subtle::ConstantTimeEq as _;

use super::token_signer::TokenSigner;

pub const JWT_TTL: chrono::Duration = chrono::Duration::minutes(5);

pub struct Client {
    pub id: String,
    pub secret: String,
}

impl Client {
    pub fn authenticates(&self, secret: &str) -> bool {
        !secret.is_empty() && self.secret.as_bytes().ct_eq(secret.as_bytes()).into()
    }
}

pub trait ClientRepo: Send + Sync {
    fn find(&self, id: &str) -> Option<&Client>;
}

pub struct VerificationKey<'a> {
    pub key_type: &'static str,
    pub curve: &'static str,
    pub algorithm: &'static str,
    pub id: &'a str,
    pub x: &'a str,
}

#[derive(Debug, thiserror::Error)]
#[error("failed to sign token")]
pub struct SigningError(#[source] pub Box<dyn std::error::Error + Send + Sync>);

#[derive(Debug, thiserror::Error)]
pub enum IssueError {
    #[error("invalid client credentials")]
    InvalidClient,
    #[error("failed to issue token")]
    Signing(#[from] SigningError),
}

pub struct AuthApplicationService<R> {
    client_repo: R,
    signer: TokenSigner,
}

impl<R: ClientRepo> AuthApplicationService<R> {
    pub fn new(client_repo: R, signer: TokenSigner) -> Self {
        Self {
            client_repo,
            signer,
        }
    }

    pub fn issue_token(&self, id: &str, secret: &str) -> Result<String, IssueError> {
        let client = self.client_repo.find(id).ok_or(IssueError::InvalidClient)?;
        if !client.authenticates(secret) {
            return Err(IssueError::InvalidClient);
        }
        Ok(self.signer.sign("maksym", JWT_TTL)?)
    }

    pub fn verification_key(&self) -> VerificationKey<'_> {
        self.signer.verification_key()
    }
}

/// Authentication operations exposed to the HTTP controller.
pub trait AuthService: Send + Sync {
    fn issue_token(&self, id: &str, secret: &str) -> Result<String, IssueError>;
    fn verification_key(&self) -> VerificationKey<'_>;
}

impl<R: ClientRepo> AuthService for AuthApplicationService<R> {
    fn issue_token(&self, id: &str, secret: &str) -> Result<String, IssueError> {
        self.issue_token(id, secret)
    }

    fn verification_key(&self) -> VerificationKey<'_> {
        self.verification_key()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jwt::token_signer::tests::verify_token;

    struct Clients([Client; 2]);

    impl ClientRepo for Clients {
        fn find(&self, id: &str) -> Option<&Client> {
            self.0.iter().find(|client| client.id == id)
        }
    }

    fn service() -> AuthApplicationService<Clients> {
        let clients = Clients([
            Client {
                id: "feed".into(),
                secret: "feed-secret".into(),
            },
            Client {
                id: "posts".into(),
                secret: "posts-secret".into(),
            },
        ]);
        AuthApplicationService::new(clients, TokenSigner::new())
    }

    #[test]
    fn issues_a_five_minute_token_for_maksym_after_client_authentication() {
        let auth = service();
        let token = auth.issue_token("posts", "posts-secret").unwrap();
        verify_token(&token, auth.verification_key(), "maksym", 300);
    }

    #[test]
    fn rejects_unknown_clients_and_incorrect_or_cross_client_secrets() {
        let auth = service();
        for (id, secret) in [
            ("unknown", "feed-secret"),
            ("feed", "wrong"),
            ("feed", ""),
            ("posts", "feed-secret"),
        ] {
            assert!(
                matches!(auth.issue_token(id, secret), Err(IssueError::InvalidClient)),
                "client {id}"
            );
        }
    }

    #[test]
    fn empty_secrets_never_authenticate_even_if_configured() {
        let client = Client {
            id: "feed".into(),
            secret: String::new(),
        };
        assert!(!client.authenticates(""));
    }
}
