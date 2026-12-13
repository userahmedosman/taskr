use std::convert::identity;
use axum::{routing::get, Router};
use crate::handlers::tasks::{root, health, task, tasks_list, create_task, update_task, delete_task};
use crate::state::AppState;
use axum::middleware;
use tower_http::trace::TraceLayer;
use crate::middlewares::request_id;
use crate::visitor::identify_visitor;


pub fn app(state: AppState) -> Router {
    let visitor_layer = middleware::from_fn_with_state(state.clone(), identify_visitor);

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
        .layer(visitor_layer)
        .layer(middleware::from_fn(request_id))
        .layer(TraceLayer::new_for_http())
}

