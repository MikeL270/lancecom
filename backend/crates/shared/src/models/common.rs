use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, TS)]
#[sqlx(type_name = "degree", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "models.ts")]
pub enum Degree {
    Aas,
    As,
    Bs,
    Ms,
    PhD,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "pagination.ts")]
pub struct Pagination {
    #[ts(optional, type = "number")]
    pub limit: Option<i64>,
    #[ts(optional, type = "number")]
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "pagination.ts")]
pub struct FilteredPagination {
    #[ts(optional, type = "number")]
    pub limit: Option<i64>,
    #[ts(optional, type = "number")]
    pub offset: Option<i64>,
    #[ts(optional)]
    pub tags: Option<String>,
    #[ts(optional)]
    pub institutions: Option<String>,
    #[ts(optional)]
    pub q: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "pagination.ts")]
pub struct Paginated<T> {
    pub items: Vec<T>,
    #[ts(type = "number")]
    pub total: i64,
    #[ts(type = "number")]
    pub total_pages: i64,
    #[ts(type = "number")]
    pub limit: i64,
    #[ts(type = "number")]
    pub offset: i64,
}

#[derive(FromRow)]
pub struct RowWithTotal<T> {
    #[sqlx(flatten)]
    pub item: T,
    pub total: i64,
}
