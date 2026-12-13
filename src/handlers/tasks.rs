use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Json};
use crate::error::AppError;
use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;
use crate::visitor::Visitor;

fn check_title(title:&str) -> Result<(), AppError> {
    let len = title.trim().len();

    if len < 5 || len > 200{
        return Err(AppError::Validation(String::from("title should be greater than 5 characters and less than 200")));
    }

    Ok(())
}
pub async fn root() -> &'static str {
    "Simple Task ToDo CRUD system created using Axum / Tokio / Rust"
}

pub async fn health() -> &'static str {
    "System is in stable health"
}

pub async fn task(visitor:Visitor, State(state):State<AppState>, Path(id):Path<i64>) -> Result<Json<Task>, AppError> {
    sqlx::query_as::<_, Task>(
        "SELECT * FROM tasks WHERE id = $1 AND owner_id = $2"
    )
        .bind(id)
        .bind(visitor.0)
        .fetch_optional(&state.pool)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound)
}

pub async fn create_task(visitor:Visitor,State(state):State<AppState>, Json(payload):Json<CreateTask>) -> Result<(StatusCode,Json<Task>),AppError> {
    check_title(&payload.title)?;

    let task = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title, owner_id) VALUES ($1, $2) RETURNING id, title, done"
    )
        .bind(payload.title.trim())
        .bind(visitor.0)
        .fetch_one(&state.pool)
        .await?;

    Ok((StatusCode::CREATED, Json(task)))
}


pub async fn update_task(visitor:Visitor, Path(id):Path<i64>,State(state):State<AppState>, Json(payload):Json<UpdateTask>) -> Result<Json<Task>, AppError> {

    if let Some(title) = &payload.title{
        check_title(&title)?;
    }

    sqlx::query_as::<_, Task>(
        "UPDATE tasks
             SET title = COALESCE($1,title),
                 done = COALESCE($2, done)
             WHERE id = $3 AND owner_id = $4
             RETURNING id, title, done"
    )
         .bind(payload.title)
         .bind(payload.done)
         .bind(id)
         .bind(visitor.0)
         .fetch_optional(&state.pool)
         .await?
         .map(Json)
         .ok_or(AppError::NotFound)


}

pub async fn delete_task(visitor:Visitor, State(state):State<AppState>, Path(id):Path<i64>) -> Result<StatusCode, AppError> {
    let result = sqlx::query(
        "DELETE FROM tasks WHERE id = $1 AND owner_id = $2"
    )
        .bind(id)
        .bind(visitor.0)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 1 {
        Ok(StatusCode::NO_CONTENT)
    }else{
        Ok(StatusCode::NOT_FOUND)
    }
}

pub async fn tasks_list(visitor:Visitor, State(state):State<AppState>) -> Result<Json<Vec<Task>>, AppError> {
    let tasks = sqlx::query_as::<_, Task>("SELECT * FROM tasks where owner_id = $1 ORDER BY id")
        .bind(visitor.0)
        .fetch_all(&state.pool)
        .await?;

    Ok(Json(tasks))
}