use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
    pub created_at: String,
    #[serde(default)]
    pub labels: Vec<String>,
}

impl Task {
    pub fn new(id: u32, title: String, labels: Vec<String>) -> Self {
        Self {
            id,
            title,
            done: false,
            created_at: Utc::now().to_rfc3339(),
            labels,
        }
    }
}
