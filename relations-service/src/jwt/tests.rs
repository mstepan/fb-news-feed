use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::SeqCst},
};

use axum::{
    Router,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    routing::get,
};
use base64ct::{Base64UrlUnpadded, Encoding};
use ed25519_compact::KeyPair;
use jwt_compact::{AlgorithmExt, Claims, Header, TimeOptions, alg::Ed25519};

use serde_json::json;

use super::{Identity, Verifier};

fn bearer(keys: &KeyPair, kid: &str, seconds: i64) -> String {
    let claims = Claims::new(json!({"iss":"fb-news-feed-auth-service","sub":"alice"}))
        .set_duration_and_issuance(&TimeOptions::default(), chrono::Duration::seconds(seconds));
    let header = Header::empty().with_key_id(kid).with_token_type("JWT");
    let token = Ed25519.token(&header, &claims, &keys.sk).unwrap();
    format!("Bearer {token}")
}

async fn verifier(keys: &KeyPair) -> (Verifier, Arc<AtomicUsize>) {
    let jwks = json!({"keys":[{"kty":"OKP","crv":"Ed25519","alg":"EdDSA","use":"sig","kid":"key","x":Base64UrlUnpadded::encode_string(keys.pk.as_ref())}]});
    let count = Arc::new(AtomicUsize::new(0));
    let calls = count.clone();
    let app = Router::new().route(
        "/auth/jwks",
        get(move || {
            let first = calls.fetch_add(1, SeqCst) == 0;
            let body = jwks.clone();
            async move {
                if first {
                    Err(StatusCode::SERVICE_UNAVAILABLE)
                } else {
                    Ok(body.to_string())
                }
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/auth/jwks", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (Verifier::new(url), count)
}

#[tokio::test]
async fn keys_are_lazy_retryable_and_shared() {
    let keys = KeyPair::generate();
    let (auth, count) = verifier(&keys).await;
    let mut headers = HeaderMap::new();
    assert_eq!(auth.subject(&headers).await, Err(StatusCode::UNAUTHORIZED));
    assert_eq!(count.load(SeqCst), 0);
    headers.insert(AUTHORIZATION, bearer(&keys, "key", 60).parse().unwrap());
    assert_eq!(
        auth.subject(&headers).await,
        Err(StatusCode::SERVICE_UNAVAILABLE)
    );
    let (a, b) = tokio::join!(auth.subject(&headers), auth.subject(&headers));
    assert_eq!(a.unwrap(), "alice");
    assert_eq!(b.unwrap(), "alice");
    for value in [
        bearer(&keys, "key", -1),
        bearer(&keys, "unknown", 60),
        bearer(&KeyPair::generate(), "key", 60),
    ] {
        headers.insert(AUTHORIZATION, value.parse().unwrap());
        assert_eq!(auth.subject(&headers).await, Err(StatusCode::UNAUTHORIZED));
    }
    assert_eq!(count.load(SeqCst), 2);
}
