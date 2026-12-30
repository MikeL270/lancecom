use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};

use std::sync::Arc;

use crate::AppState;
use crate::error::AppError;
use shared::models::common::{Paginated, Pagination};
use shared::models::public::Project;

pub fn project_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(all_projects))
        .route("/{id}", get(project_by_id))
}

pub async fn all_projects(
    State(state): State<Arc<AppState>>,
    Query(params): Query<Pagination>,
) -> Result<Json<Paginated<Project>>, AppError> {
    let limit = params.limit.unwrap_or(4).clamp(1, 100);
    let offset = params.offset.unwrap_or(0).max(0);

    let projects = Project::list_page(&state.pool, limit, offset).await?;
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
