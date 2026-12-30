use axum::http::{HeaderMap, StatusCode, header::AUTHORIZATION};
use base64ct::{Base64UrlUnpadded, Encoding};
use ed25519_compact::PublicKey;
use jwt_compact::{AlgorithmExt, TimeOptions, UntrustedToken, alg::Ed25519};
use serde::Deserialize;
use std::time::Duration;
use tokio::sync::OnceCell;

pub(crate) struct Verifier {
    url: String,
    key: OnceCell<(String, PublicKey)>,
}

#[derive(Deserialize)]
struct Jwks {
    keys: [Jwk; 1],
}

#[derive(Deserialize)]
struct Jwk {
    kid: String,
    kty: String,
    crv: String,
    alg: String,
    #[serde(rename = "use")]
    purpose: String,
    x: String,
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    sub: String,
}

impl Verifier {
    pub(crate) fn new(url: String) -> Self {
        Self {
            url,
            key: OnceCell::new(),
        }
    }

    async fn fetch_key(
        &self,
    ) -> Result<(String, PublicKey), Box<dyn std::error::Error + Send + Sync>> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        let response = client.get(&self.url).send().await?;
        if !response.status().is_success() {
            return Err("JWKS request failed".into());
        }
        let Jwks { keys: [key] } = response.json().await?;
        if key.kty != "OKP"
            || key.crv != "Ed25519"
            || key.alg != "EdDSA"
            || key.purpose != "sig"
            || key.kid.trim().is_empty()
        {
            return Err("invalid auth-service signing key".into());
        }
        let bytes = Base64UrlUnpadded::decode_vec(&key.x)?;
        Ok((key.kid, PublicKey::from_slice(&bytes)?))
    }
}

#[async_trait::async_trait]
pub(crate) trait Identity: Send + Sync {
    async fn subject(&self, headers: &HeaderMap) -> Result<String, StatusCode>;
}

#[async_trait::async_trait]
impl Identity for Verifier {
    async fn subject(&self, headers: &HeaderMap) -> Result<String, StatusCode> {
        let invalid = StatusCode::UNAUTHORIZED;
        let (scheme, encoded) = headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split_once(' '))
            .ok_or(invalid)?;
        if !scheme.eq_ignore_ascii_case("bearer") {
            return Err(invalid);
        }
        let token = UntrustedToken::new(encoded).map_err(|_| invalid)?;
        let kid = token.header().key_id.as_ref().ok_or(invalid)?;
        if token.algorithm() != "EdDSA" || token.header().token_type.as_deref() != Some("JWT") {
            return Err(invalid);
        }
        let (id, key) = self
            .key
            .get_or_try_init(|| self.fetch_key())
            .await
            .map_err(|err| {
                eprintln!("JWKS initialization failed: {err}");
                StatusCode::SERVICE_UNAVAILABLE
            })?;
        if kid != id {
            return Err(invalid);
        }
        let verified = Ed25519
            .validator::<Claims>(key)
            .validate(&token)
            .map_err(|_| invalid)?;
        let claims = verified
            .claims()
            .validate_expiration(&TimeOptions::from_leeway(chrono::Duration::zero()))
            .map_err(|_| invalid)?;
        if claims.custom.iss != "fb-news-feed-auth-service" || claims.custom.sub.trim().is_empty() {
            return Err(invalid);
        }
        Ok(claims.custom.sub.clone())
    }
}

#[cfg(test)]
#[path = "jwt_tests.rs"]
mod tests;
