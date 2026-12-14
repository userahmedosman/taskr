mod state;
mod routes;
mod handlers;
mod models;
mod error;
mod middlewares;
mod visitor;
mod config;

use std::sync::Arc;
use crate::routes::app;
use crate::state::AppState;
use std::time::Duration;
use sqlx::postgres::PgPoolOptions;
use crate::config::Config;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().expect("Failed to initialize dotenvy.");

    tracing_subscriber::fmt().with_env_filter(
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "taskr=debug,tower_http=dubug,sqlx=warn".into()),).init();

    let config = Arc::new(Config::from_env());
    let database_url = config.database_url.as_str();
    let port = config.port;
    let db= PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::new(10, 0))
        .connect(database_url).await.expect("Failed to connect to the database.");

    sqlx::migrate!("src/migrations")
        .run(&db)
        .await.expect("Failed to run migrations");
    let pool = db.clone();

    let state = AppState{pool:db, config:config.clone()};

    let app = app(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:7878").await.unwrap();
    tracing::info!("Server Listening on 127.0.0.1:{port}");
    axum::serve(listener, app).with_graceful_shutdown(shutdown_info())
        .await
        .unwrap();

    pool.close().await;
    tracing::info!("server shutting down.... ✅ done");
}

async fn shutdown_info() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.expect("failed to install ctrl+c signal handler");
    };
    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
        .expect("failed to install signal handler")
        .recv()
        .await;

    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select!{
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("signal received, shutting down...");
}