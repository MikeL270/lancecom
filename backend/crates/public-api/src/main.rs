use axum::Router;
use shared::dbase::connect;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::trace::TraceLayer;

use tracing::log::info;
use tracing_subscriber::EnvFilter;

use public_api::AppState;
use public_api::routers::projects::project_router;
use public_api::routers::tags::tag_router;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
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
        .with_state(shared_state)
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
