use serde::{Serialize, Deserialize};
use sqlx::FromRow;
#[derive(Serialize, FromRow, Debug)]
pub struct Task{
   pub id: i64,
   pub title: String,
   pub done: bool
}

#[derive(Deserialize)]
pub struct CreateTask{
   pub title: String,
}

#[derive(Deserialize)]
pub struct UpdateTask{
   pub title: Option<String>,
   pub done: Option<bool>,
}