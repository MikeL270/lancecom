pub mod error;
pub mod routers;

pub struct AppState {
    pub pool: shared::PgPool,
}
