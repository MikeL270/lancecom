use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};

use std::sync::Arc;

use crate::AppState;
use crate::error::AppError;

use shared::models::public::Institution;

pub fn institution_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(all))
        .route("/{id}", get(by_id))
}

pub async fn all(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Institution>>, AppError> {
    let tags = Institution::list_all(&state.pool).await?;
    Ok(Json(tags))
}

pub async fn by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<Json<Institution>, AppError> {
    let institution = Institution::get_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(institution))
}
