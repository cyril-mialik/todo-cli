use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

use crate::task::Task;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Storage {
    pub next_id: u32,
    pub tasks: Vec<Task>,
}

pub fn storage_path(cli_file: &Option<PathBuf>) -> Result<PathBuf> {
    if let Some(p) = cli_file {
        return Ok(p.clone());
    }

    let home = env::var("HOME").context("HOME wasn't set")?;
    Ok(PathBuf::from(home).join(".todo.json"))
}

pub fn load(path: &PathBuf) -> Result<Storage> {
    if !path.exists() {
        return Ok(Storage {
            next_id: 1,
            tasks: vec![],
        });
    }

    let data = fs::read_to_string(path)?;
    if data.trim().is_empty() {
        return Ok(Storage {
            next_id: 1,
            tasks: vec![],
        });
    }

    Ok(serde_json::from_str(&data)?)
}

pub fn save(path: &PathBuf, storage: &Storage) -> Result<()> {
    let data = serde_json::to_string_pretty(storage)?;
    fs::write(path, data).with_context(|| format!("Can't load the record: {}", path.display()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::priority::Priority;
    use crate::status::Status;
    use crate::task::Task;
    use chrono::Local;
    use rstest::*;
    use tempfile::tempdir;

    #[fixture]
    fn tasks_file() -> (tempfile::TempDir, PathBuf) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        (dir, path)
    }

    #[rstest]
    fn load_missing_file_returns_empty_storage(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;
        let storage = load(&path).unwrap();
        assert!(storage.tasks.is_empty());
        assert_eq!(storage.next_id, 1);
    }

    #[rstest]
    fn load_empty_file_returns_empty_storage(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;
        fs::write(&path, "   \n").unwrap();

        let storage = load(&path).unwrap();
        assert!(storage.tasks.is_empty());
        assert_eq!(storage.next_id, 1);
    }

    #[rstest]
    fn load_invalid_json_returns_error(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;
        fs::write(&path, "{ not json").unwrap();

        let err = load(&path).unwrap_err();

        let chain: Vec<String> = err.chain().map(|e| e.to_string()).collect();
        let full = chain.join(" | ");

        assert!(
            full.to_lowercase().contains("key must be a string")
                || full.to_lowercase().contains("json"),
            "expected JSON parse error, got: {full}"
        );
    }

    #[rstest]
    fn save_then_load_roundtrip(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;

        let storage = Storage {
            next_id: 2,
            tasks: vec![Task {
                id: 1,
                title: "Roundtrip".into(),
                priority: Priority::Medium,
                status: Status::Pending,
                created_at: Local::now(),
            }],
        };
        save(&path, &storage).unwrap();

        let loaded = load(&path).unwrap();
        assert_eq!(loaded.tasks.len(), 1);
        assert_eq!(loaded.tasks[0].title, "Roundtrip");
        assert_eq!(loaded.tasks[0].priority, Priority::Medium);
        assert_eq!(loaded.tasks[0].status, Status::Pending);
        assert_eq!(loaded.next_id, 2);
    }

    #[rstest]
    fn save_creates_pretty_json(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;

        let storage = Storage {
            next_id: 2,
            tasks: vec![Task {
                id: 1,
                title: "Pretty".into(),
                priority: Priority::High,
                status: Status::Done,
                created_at: Local::now(),
            }],
        };
        save(&path, &storage).unwrap();

        let content = fs::read_to_string(&path).unwrap();
        assert!(
            content.contains('\n'),
            "expected pretty-printed JSON with newlines"
        );
        assert!(content.contains("\"title\": \"Pretty\""));
    }
}
