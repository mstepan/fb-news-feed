use base64ct::{Base64UrlUnpadded, Encoding};
use chrono::Duration;
use ed25519_compact::KeyPair;
use jwt_compact::{alg::Ed25519, prelude::*};
use serde::Serialize;

use super::application::{SigningError, VerificationKey};

pub struct TokenSigner {
    keys: KeyPair,
    public_key: String,
}

impl TokenSigner {
    pub fn new() -> Self {
        let keys = KeyPair::generate();
        let public_key = Base64UrlUnpadded::encode_string(keys.pk.as_ref());
        Self { keys, public_key }
    }

    pub(crate) fn sign(&self, subject: &str, ttl: Duration) -> Result<String, SigningError> {
        let claims = Claims::new(Subject { sub: subject })
            .set_duration_and_issuance(&TimeOptions::default(), ttl);
        let header = Header::empty().with_key_id(&self.public_key);
        Ed25519
            .token(&header, &claims, &self.keys.sk)
            .map_err(|error| SigningError(Box::new(error)))
    }

    pub(crate) fn verification_key(&self) -> VerificationKey<'_> {
        VerificationKey {
            key_type: "OKP",
            curve: "Ed25519",
            algorithm: "EdDSA",
            id: &self.public_key,
            x: &self.public_key,
        }
    }
}

impl Default for TokenSigner {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Serialize)]
struct Subject<'a> {
    sub: &'a str,
}
