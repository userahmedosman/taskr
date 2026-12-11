use serde_json::json;
use axum::{
    response::{ IntoResponse, Response},
    http::{ StatusCode},
    Json
};

pub enum AppError {
    NotFound,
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
            AppError::DatabaseError(err) =>
                {
                    tracing::error!("{}:?", err);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
                }
        };
            (status, Json(json!({"error": message}))).into_response()
    }
}