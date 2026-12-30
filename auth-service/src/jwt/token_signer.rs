use base64ct::Encoding as _;
use jwt_compact::AlgorithmExt as _;

use super::application::{SigningError, VerificationKey};

pub struct TokenSigner {
    keys: ed25519_compact::KeyPair,
    public_key: String,
}

impl TokenSigner {
    pub fn new() -> Self {
        let keys = ed25519_compact::KeyPair::generate();
        let public_key = base64ct::Base64UrlUnpadded::encode_string(keys.pk.as_ref());
        Self { keys, public_key }
    }

    pub(crate) fn sign(
        &self,
        subject: &str,
        ttl: chrono::Duration,
    ) -> Result<String, SigningError> {
        let claims = jwt_compact::Claims::new(Subject { sub: subject })
            .set_duration_and_issuance(&jwt_compact::TimeOptions::default(), ttl);
        let header = jwt_compact::Header::empty().with_key_id(&self.public_key);
        jwt_compact::alg::Ed25519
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

#[derive(serde::Serialize)]
struct Subject<'a> {
    sub: &'a str,
}
