use super::User;
use crate::{App, database_error};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
};
use std::sync::Arc;

pub(crate) async fn create(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    body: Result<Json<User>, JsonRejection>,
) -> Result<StatusCode, StatusCode> {
    app.verifier.subject(&headers).await?;
    let Json(user) = body.map_err(|err| match err.status() {
        StatusCode::UNPROCESSABLE_ENTITY => StatusCode::BAD_REQUEST,
        status => status,
    })?;
    if !user.is_valid() {
        return Err(StatusCode::BAD_REQUEST);
    }
    if app
        .store
        .insert_if_absent(&user)
        .await
        .map_err(database_error)?
    {
        Ok(StatusCode::CREATED)
    } else {
        Err(StatusCode::CONFLICT)
    }
}
