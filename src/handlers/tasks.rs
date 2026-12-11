use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Json};
use crate::error::AppError;
use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;
pub async fn root() -> &'static str {
    "Simple Task ToDo CRUD system created using Axum / Tokio / Rust"
}

pub async fn health() -> &'static str {
    "System is in stable health"
}

pub async fn task(State(state):State<AppState>, Path(id):Path<i64>) -> Result<Json<Task>, AppError> {
    sqlx::query_as::<_, Task>(
        "SELECT * FROM tasks WHERE id = $1"
    )
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound)
}

pub async fn create_task(State(state):State<AppState>, Json(payload):Json<CreateTask>) -> Result<(StatusCode,Json<Task>),AppError> {

    let task = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title) VALUES ($1) RETURNING id, title, done"
    ).bind(payload.title)
        .fetch_one(&state.pool)
        .await?;

    Ok((StatusCode::CREATED, Json(task)))
}


pub async fn update_task(Path(id):Path<i64>,State(state):State<AppState>, Json(payload):Json<UpdateTask>) -> Result<Json<Task>, AppError> {
     sqlx::query_as::<_, Task>(
        "UPDATE tasks
             SET title = COALESCE($1,title),
                 done = COALESCE($2, done)
             WHERE id = $3
             RETURNING id, title, done"
    ).bind(payload.title)
    .bind(payload.done)
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
        .map(Json)
    .ok_or(AppError::NotFound)


}

pub async fn delete_task(State(state):State<AppState>, Path(id):Path<i64>) -> Result<StatusCode, AppError> {
    let result = sqlx::query(
        "DELETE FROM tasks WHERE id = $1"
    ).bind(id)
        .execute(&state.pool)
    .await?;

    if result.rows_affected() == 1 {
        Ok(StatusCode::NO_CONTENT)
    }else{
        Ok(StatusCode::NOT_FOUND)
    }
}

pub async fn tasks_list(State(state):State<AppState>) -> Result<Json<Vec<Task>>, AppError> {
    let tasks = sqlx::query_as::<_, Task>("SELECT * FROM tasks ORDER BY id")
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(tasks))
}