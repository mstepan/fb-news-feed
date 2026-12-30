use chrono::Duration;
use subtle::ConstantTimeEq;

pub const JWT_TTL: Duration = Duration::minutes(5);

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

pub trait TokenSigner: Send + Sync {
    fn sign(&self, subject: &str, ttl: Duration) -> Result<String, SigningError>;
    fn verification_key(&self) -> VerificationKey<'_>;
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

pub struct AuthApplicationService<R, S> {
    client_repo: R,
    signer: S,
}

impl<R: ClientRepo, S: TokenSigner> AuthApplicationService<R, S> {
    pub fn new(client_repo: R, signer: S) -> Self {
        Self { client_repo, signer }
    }

    pub fn issue_token(&self, id: &str, secret: &str) -> Result<String, IssueError> {
        let client = self.client_repo.find(id).ok_or(IssueError::InvalidClient)?;
        if !client.authenticates(secret) {
            return Err(IssueError::InvalidClient);
        }
        Ok(self.signer.sign(&client.id, JWT_TTL)?)
    }

    pub fn verification_key(&self) -> VerificationKey<'_> {
        self.signer.verification_key()
    }
}
