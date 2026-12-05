use serde::{Serialize, Deserialize};

#[derive(Serialize, Clone)]
pub struct Task{
   pub id: u32,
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