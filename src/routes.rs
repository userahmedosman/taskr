use axum::{routing::get, Router, Json};
use axum::http::StatusCode;
use crate::handlers::tasks;
use crate::handlers::tasks::{root, health, tasks, tasks_list, create_task};
use crate::state::AppState;

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/tasks/{id}", get(tasks))
        .route("/tasks", get(tasks_list).post(create_task)).with_state(state)
}

