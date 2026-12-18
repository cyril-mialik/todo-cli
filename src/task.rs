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

pub fn format_task(
    id: &str,
    priority: &str,
    status: &str,
    created: &str,
    description: &str,
) -> String {
    format!(
        "| {:<4} | {:<8} | {:<12} | {:<20} | {} |",
        id, priority, status, created, description
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    fn format_row_has_expected_widths() {
        let row = format_task("1", "Medium", "In Progress", "2026-12-18 14:52", "Buy milk");

        assert!(row.contains("| 1    |"));
        assert!(row.contains("| Medium   |"));
        assert!(row.contains("| In Progress  |"));
        assert!(row.ends_with("| Buy milk |"));
    }
}
