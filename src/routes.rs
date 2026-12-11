use axum::{routing::get, Router};
use crate::handlers::tasks::{root, health, task, tasks_list, create_task, update_task, delete_task};
use crate::state::AppState;
use axum::middleware;
use tower_http::trace::TraceLayer;
use crate::middlewares;
use crate::middlewares::request_id;


pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/tasks/{id}",
               get(task)
              .patch(update_task)
        .delete(delete_task))
        .route("/tasks",
               get(tasks_list)
               .post(create_task))
        .with_state(state)
        .layer(middleware::from_fn(request_id))
        .layer(TraceLayer::new_for_http())
}

