use axum::{routing::get, Router};
use crate::handlers::tasks::{root, health, task, tasks_list, create_task, update_task, delete_task};
use crate::state::AppState;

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
}

