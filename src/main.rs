mod state;
mod routes;
mod handlers;
mod models;
mod error;
mod middlewares;
mod visitor;

use crate::routes::app;
use crate::state::AppState;
use std::time::Duration;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().expect("Failed to initialize dotenvy.");

    tracing_subscriber::fmt().with_env_filter(
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "taskr=debug,tower_http=dubug,sqlx=warn".into()),).init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let cookie_secure = std::env::var("COOKIE_SECURE").map(|v| v == "true").unwrap_or(false);

    let db= PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::new(10, 0))
        .connect(&database_url).await.expect("Failed to connect to the database.");

    sqlx::migrate!("src/migrations")
        .run(&db)
        .await.expect("Failed to run migrations");
    let state = AppState{pool:db, cookie_secure};

    let app = app(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:7878").await.unwrap();
    tracing::info!("Server Listening on 127.0.0.1:7878");
    axum::serve(listener, app).await.unwrap();
}

