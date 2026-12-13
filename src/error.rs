use serde_json::json;
use axum::{
    response::{ IntoResponse, Response},
    http::{ StatusCode},
    Json
};

pub enum AppError {
    NotFound,
    Validation(String),
    InternalServerError(String),
    DatabaseError(sqlx::Error),
}
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::DatabaseError(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "not found".to_string()),

            AppError::Validation(msg) => (StatusCode::UNPROCESSABLE_ENTITY, msg.clone()),
            AppError::InternalServerError(msg) => {
                 tracing::error!("server_error{}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, msg.clone())},
            AppError::DatabaseError(err) =>
                {
                    tracing::error!("database_error{}:?", err);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Database failed to handle operation".to_string())
                }
        };
            (status, Json(json!({"error": message}))).into_response()
    }
}