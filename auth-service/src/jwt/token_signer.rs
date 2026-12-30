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
        let mut id = [0u8; 16];
        getrandom::fill(&mut id).map_err(|error| SigningError(Box::new(error)))?;
        let claims = jwt_compact::Claims::new(TokenClaims {
            iss: "fb-news-feed-auth-service",
            sub: subject,
            jti: base64ct::Base64UrlUnpadded::encode_string(&id),
        })
        .set_duration_and_issuance(&jwt_compact::TimeOptions::default(), ttl);
        let header = jwt_compact::Header::empty()
            .with_token_type("JWT")
            .with_key_id(&self.public_key);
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
struct TokenClaims<'a> {
    iss: &'static str,
    jti: String,
    sub: &'a str,
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn verify_token(
        encoded: &str,
        key: VerificationKey<'_>,
        subject: &str,
        seconds: i64,
    ) -> String {
        let token = jwt_compact::UntrustedToken::new(encoded).unwrap();
        assert_eq!(token.algorithm(), key.algorithm);
        assert_eq!(token.header().token_type.as_deref(), Some("JWT"));
        assert_eq!(token.header().key_id.as_deref(), Some(key.id));
        assert_eq!(key.id, key.x);
        assert_eq!(
            (key.key_type, key.curve, key.algorithm),
            ("OKP", "Ed25519", "EdDSA")
        );
        let jwk: jwt_compact::jwk::JsonWebKey = serde_json::from_value(json!({
            "kty": key.key_type, "crv": key.curve, "x": key.x
        }))
        .unwrap();
        let public = ed25519_compact::PublicKey::try_from(&jwk).unwrap();
        let verified: jwt_compact::Token<serde_json::Value> = jwt_compact::alg::Ed25519
            .validator(&public)
            .validate(&token)
            .unwrap();
        let claims = verified.claims();
        claims
            .validate_expiration(&jwt_compact::TimeOptions::default())
            .unwrap();
        assert_eq!(claims.custom["iss"], "fb-news-feed-auth-service");
        assert_eq!(claims.custom["sub"], subject);
        let id = claims.custom["jti"].as_str().unwrap();
        assert!(!id.is_empty());
        assert_eq!(
            claims.expiration.unwrap() - claims.issued_at.unwrap(),
            chrono::Duration::seconds(seconds)
        );
        id.to_owned()
    }

    #[test]
    fn published_key_verifies_tokens_with_distinct_ids() {
        let signer = TokenSigner::new();
        let issue = || {
            let token = signer.sign("feed", chrono::Duration::seconds(90)).unwrap();
            verify_token(&token, signer.verification_key(), "feed", 90)
        };
        assert_ne!(issue(), issue());
    }
}
