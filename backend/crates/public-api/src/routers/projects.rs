use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};

use std::sync::Arc;

use crate::AppState;
use crate::error::AppError;
use shared::models::public::Project;

pub fn project_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(all_projects))
        .route("/{id}", get(project_by_id))
}

pub async fn all_projects(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Project>>, AppError> {
    let projects = Project::list_page(&state.pool, 10, 0).await?;
    Ok(Json(projects))
}

pub async fn project_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<Json<Project>, AppError> {
    let project = Project::get_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(project))
}
