use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};

use std::sync::Arc;

use crate::AppState;
use crate::error::AppError;
use shared::models::public::Tag;

pub fn tag_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(all_tags))
        .route("/{id}", get(tag_by_id))
}

pub async fn all_tags(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Tag>>, AppError> {
    let tags = Tag::list_page(&state.pool, 10, 0).await?;
    Ok(Json(tags))
}

pub async fn tag_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<Json<Tag>, AppError> {
    let tag = Tag::get_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(tag))
}
