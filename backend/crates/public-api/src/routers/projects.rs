use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};

use std::sync::Arc;

use crate::AppState;
use crate::error::AppError;
use shared::models::common::{FilteredPagination, Paginated};
use shared::models::public::{ProjectDetail, ProjectStub};

use crate::routers::common::parse_query_to_id;

pub fn project_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(stubs))
        .route("/{id}", get(by_id))
}

pub async fn stubs(
    State(state): State<Arc<AppState>>,
    Query(params): Query<FilteredPagination>,
) -> Result<Json<Paginated<ProjectStub>>, AppError> {
    let limit = params.limit.unwrap_or(4).clamp(1, 100);
    let offset = params.offset.unwrap_or(0).max(0);

    let tag_ids: Vec<i32> = parse_query_to_id(params.tags.as_deref())?;
    let institution_ids: Vec<i32> = parse_query_to_id(params.institutions.as_deref())?;
    let projects = ProjectStub::list_page(
        &state.pool,
        limit,
        offset,
        &tag_ids,
        &institution_ids,
        params.q.as_deref(),
    )
    .await?;
    Ok(Json(projects))
}

pub async fn by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<Json<ProjectDetail>, AppError> {
    let project = ProjectDetail::get_by_id(&state.pool, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(project))
}
