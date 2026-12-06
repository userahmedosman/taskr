use std::sync::{Arc, Mutex};
use crate::models::Task;


#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<Vec<Task>>>,
    pub next_id: Arc<Mutex<u32>>
}

impl AppState {
    pub fn new() -> Self {
       let seed = vec![
            Task{id:1, title:"title1".to_string(), done:false},
            Task{id:2, title:"title2".to_string(), done:false},
            Task{id:3, title:"title3".to_string(), done:false},
            Task{id:4, title:"title4".to_string(), done:false},
        ];
        let total = seed.len() as u32;
        AppState {
            tasks: Arc::new(Mutex::new(seed)),
            next_id: Arc::new(Mutex::new(total+1)),
        }
    }
}