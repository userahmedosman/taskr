mod models;
mod state;
mod routes;
mod handlers;

use crate::routes::app;
use crate::state::AppState;

#[tokio::main]
async fn main() {
    let state = AppState::new();
    let app = app(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:7878").await.unwrap();
    println!("Server Listening on 127.0.0.1:7878");
    let app =
    axum::serve(listener, app).await.unwrap();
}

