use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Json};
use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;


pub fn internal_errors(err: sqlx::Error) -> StatusCode {
    eprintln!("Internal error: {}", err);
    StatusCode::INTERNAL_SERVER_ERROR
}
pub async fn root() -> &'static str {
    "Simple Task ToDo CRUD system created using Axum / Tokio / Rust"
}

pub async fn health() -> &'static str {
    "System is in stable health"
}

pub async fn task(State(state):State<AppState>, Path(id):Path<i64>) -> Result<Json<Task>, StatusCode> {
    let task = sqlx::query_as::<_, Task>(
        "SELECT * FROM tasks WHERE id = $1"
    )
        .bind(id)
        .fetch_one(&state.pool)
        .await
        .map_err(internal_errors)?;

    Ok(Json(task))
}

pub async fn create_task(State(state):State<AppState>, Json(payload):Json<CreateTask>) -> Result<(StatusCode,Json<Task>),StatusCode> {

    let task = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title) VALUES ($1) RETURNING id, title, done"
    ).bind(payload.title)
        .fetch_one(&state.pool)
        .await
        .map_err(internal_errors)?;

    Ok((StatusCode::CREATED, Json(task)))
}


pub async fn update_task(Path(id):Path<i64>,State(state):State<AppState>, Json(payload):Json<UpdateTask>) -> Result<Json<Task>, StatusCode> {
    let task = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET title = $1, done = $2 WHERE id = $3"
    ).bind(payload.title)
    .bind(payload.done)
    .bind(id)
    .fetch_one(&state.pool)
    .await
    .map_err(internal_errors)?;


    Ok(Json(task))

}

pub async fn delete_task(State(state):State<AppState>, Path(id):Path<i64>) -> Result<(), StatusCode> {
     sqlx::query_as::<_, Task>(
        "DELETE FROM tasks WHERE id = $1"
    ).bind(id)
        .fetch_one(&state.pool)
    .await
        .map_err(internal_errors)?;

    Ok(())
}

pub async fn tasks_list(State(state):State<AppState>) -> Result<Json<Vec<Task>>, StatusCode>{
    let tasks = sqlx::query_as::<_, Task>("SELECT * FROM tasks ORDER BY id")
    .fetch_all(&state.pool)
    .await
        .map_err(internal_errors)?;

    Ok(Json(tasks))
}