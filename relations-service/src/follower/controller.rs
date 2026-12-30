use super::application::{Change, ChangeError, apply_change};
use crate::App;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use std::sync::Arc;

pub(crate) async fn follow(
    State(app): State<Arc<App>>,
    Path(target): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    app.apply(Change::Follow, &target, &headers).await
}

pub(crate) async fn unfollow(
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
        match apply_change(self.store.as_ref(), change, &follower, target).await {
            Ok(()) => Ok(StatusCode::NO_CONTENT),
            Err(ChangeError::InvalidRelationship) => Err(StatusCode::BAD_REQUEST),
            Err(ChangeError::TargetNotFound) => Err(StatusCode::NOT_FOUND),
            Err(ChangeError::Database(err)) => Err(crate::database_error(err)),
        }
    }
}
