use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;

pub async fn root() -> &'static str {
    "Backend initiated through axum and tokio"
}

pub async fn health() -> &'static str {
    "Server ready after health check"
}

pub async fn tasks(State(state):State<AppState>, Path(id):Path<u32>) -> Result<Json<Task>, StatusCode> {
    let tasks = state.tasks.lock().unwrap();

    tasks.iter()
        .find(|task|task.id == id)
        .map(|t| Json(t.clone()))
        .ok_or(StatusCode::NOT_FOUND)
}

pub async fn create_task(State(state):State<AppState>, Json(payload):Json<CreateTask>) -> (StatusCode,Json<Task>) {

    let mut tasks = state.tasks.lock().unwrap();
    let mut next_id = state.next_id.lock().unwrap();

    let task = Task {
        id:*next_id,
        title: payload.title,
        done: false
    };

    *next_id+=1;
    tasks.push(task.clone());

    (StatusCode::CREATED, Json(task))
}

pub async fn tasks_list(State(state):State<AppState>) -> Json<Vec<Task>>{
    let tasks = state.tasks.lock().unwrap();

    Json(tasks.clone())
}