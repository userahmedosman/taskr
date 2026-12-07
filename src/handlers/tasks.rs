use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;

pub async fn root() -> &'static str {
    "Simple Task ToDo CRUD system created using Axum / Tokio / Rust"
}

pub async fn health() -> &'static str {
    "System is in stable health"
}

pub async fn task(State(state):State<AppState>, Path(id):Path<u32>) -> Result<Json<Task>, StatusCode> {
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


pub async fn update_task(Path(task_id):Path<u32>,State(state):State<AppState>, Json(payload):Json<UpdateTask>) -> Result<Json<Task>, StatusCode> {
    let mut tasks = state.tasks.lock().unwrap();

    let task = tasks.iter_mut().find(|task|task.id == task_id).ok_or(StatusCode::NOT_FOUND)?;

    if let Some(title) = payload.title {
        task.title = title;
    }
    if let Some(done) = payload.done {
        task.done = done;
    }

    Ok(Json(task.clone()))

}

pub async fn delete_task(State(state):State<AppState>, Path(id):Path<u32>) -> StatusCode {
    let mut tasks = state.tasks.lock().unwrap();
    
    let total = tasks.len();
    
    tasks.retain(|task|task.id != id);

    if tasks.len() < total{
        StatusCode::NO_CONTENT
    }else{
        StatusCode::NOT_FOUND
    }
}

pub async fn tasks_list(State(state):State<AppState>) -> Json<Vec<Task>>{
    let tasks = state.tasks.lock().unwrap();

    Json(tasks.clone())
}