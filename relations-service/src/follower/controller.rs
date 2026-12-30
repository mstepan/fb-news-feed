use super::application::{Change, Relationship, RelationshipStore};
use crate::jwt::Identity;
use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, put},
};
use std::sync::Arc;

struct App {
    verifier: Box<dyn Identity>,
    store: Box<dyn RelationshipStore>,
}

pub(crate) fn router(
    verifier: impl Identity + 'static,
    store: impl RelationshipStore + 'static,
) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route(
            "/users/{user_to_follow_id}/follow",
            put(follow).delete(unfollow),
        )
        .with_state(Arc::new(App {
            verifier: Box::new(verifier),
            store: Box::new(store),
        }))
}

async fn follow(
    State(app): State<Arc<App>>,
    Path(target): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    app.apply(Change::Follow, &target, &headers).await
}

async fn unfollow(
    State(app): State<Arc<App>>,
    Path(target): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    app.apply(Change::Unfollow, &target, &headers).await
}

impl App {
    async fn apply(
        &self,
        change: Change,
        target: &str,
        headers: &HeaderMap,
    ) -> Result<StatusCode, StatusCode> {
        let follower = self.verifier.subject(headers).await?;
        let relationship = Relationship::new(&follower, target).ok_or(StatusCode::BAD_REQUEST)?;
        self.store
            .apply(change, relationship)
            .await
            .map_err(|err| {
                eprintln!("relationship write failed: {err}");
                StatusCode::SERVICE_UNAVAILABLE
            })?;
        Ok(StatusCode::NO_CONTENT)
    }
}

#[cfg(test)]
#[path = "controller_test.rs"]
mod tests;
