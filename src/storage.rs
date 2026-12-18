use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

use crate::task::Task;

#[derive(Serialize, Deserialize, Default)]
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
