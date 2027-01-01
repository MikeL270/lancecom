use axum::Router;
use shared::dbase::connect;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use tracing::log::info;
use tracing_subscriber::EnvFilter;

use public_api::AppState;
use public_api::routers::{
    institutions::institution_router, projects::project_router, tags::tag_router,
};

use axum::http::{HeaderValue, Method};

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let origin = std::env::var("ALLOWED_ORIGIN")
        .unwrap_or_else(|_| "http://localhost:5173".to_string())
        .parse::<HeaderValue>()
        .expect("invalid ALLOWED_ORIGIN");

    let cors = CorsLayer::new()
        .allow_origin(origin)
        .allow_methods([Method::GET]);

    let pool_res = connect(&db_url, 5).await;

    let pool = match pool_res {
        Ok(pool) => pool,
        Err(error) => panic!("Failed to connect to the database: {error:?}"),
    };

    let shared_state = Arc::new(AppState { pool });

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .or_else(|_| EnvFilter::try_new("public_api=error,tower_http=warn"))
                .unwrap(),
        )
        .init();

    let app = Router::new()
        .nest("/tags", tag_router())
        .nest("/projects", project_router())
        .nest("/institutions", institution_router())
        .with_state(shared_state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
