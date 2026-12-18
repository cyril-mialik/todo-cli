use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

use crate::{priority::Priority, status::Status};

#[derive(Serialize, Deserialize, Debug)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub status: Status,
    pub priority: Priority,
    pub created_at: DateTime<Local>,
}
