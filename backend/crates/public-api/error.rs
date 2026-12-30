use axum::{
    JSON,
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub enum AppError {
    NotFound,
    BadRequest(String),
    Database(shared::DbError),
}
