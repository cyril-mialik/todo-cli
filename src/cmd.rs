use anyhow::{Context, Result};
use chrono::Local;
use std::path::PathBuf;

use crate::{
    priority::Priority,
    status::Status,
    storage::{load, save},
    task::Task,
};

fn format_row(id: &str, priority: &str, status: &str, created: &str, description: &str) -> String {
    format!(
        "| {:<4} | {:<8} | {:<12} | {:<20} | {} |",
        id, priority, status, created, description
    )
}

pub fn add(path: &PathBuf, title: String, priority: Priority, status: Status) -> Result<()> {
    let mut storage = load(path)?;
    let id = storage.next_id;

    storage.next_id += 1;
    storage.tasks.push(Task {
        id,
        title: title.clone(),
        priority,
        status,
        created_at: Local::now(),
    });
    save(path, &storage)?;

    println!("The task has added #{}: '{}'", id, title);
    Ok(())
}

pub fn list(path: &PathBuf, priority: Option<Priority>, status: Option<Status>) -> Result<()> {
    let storage = load(path)?;
    let tasks: Vec<&Task> = storage
        .tasks
        .iter()
        .filter(|task| {
            status.map_or(true, |s| task.status == s)
                && priority.map_or(true, |p| task.priority == p)
        })
        .collect();

    if tasks.is_empty() {
        println!("There are no tasks.");
        return Ok(());
    }

    println!(
        "{}",
        format_row("ID", "Priority", "Status", "Created", "Description")
    );
    println!("{}", "-".repeat(70));

    for t in tasks {
        let status = match t.status {
            Status::Pending => "Pending",
            Status::InProgress => "In Progress",
            Status::Done => "Done",
        };
        let created = t.created_at.format("%Y-%m-%d %H:%M").to_string();
        println!(
            "{}",
            format_row(
                &t.id.to_string(),
                &t.priority.to_string(),
                status,
                &created,
                &t.title
            )
        );
    }

    Ok(())
}

pub fn update(
    path: &PathBuf,
    id: u32,
    priority: Option<Priority>,
    status: Option<Status>,
) -> Result<()> {
    if priority.is_none() && status.is_none() {
        println!("There is no any options for updating.");
        return Ok(());
    }

    let mut storage = load(path)?;
    let task = storage
        .tasks
        .iter_mut()
        .find(|task| task.id == id)
        .with_context(|| format!("The task #{} not found.", id))?;

    task.status = status.map_or(task.status, |status| status);
    task.priority = priority.map_or(task.priority, |priority| priority);

    save(path, &storage)?;
    println!("The task #{id} has been updated.");

    Ok(())
}

pub fn remove(path: &PathBuf, id: u32) -> Result<()> {
    let mut storage = load(path)?;
    let before = storage.tasks.len();

    storage.tasks.retain(|task| task.id != id);
    if storage.tasks.len() == before {
        anyhow::bail!("The task #{} not found.", id);
    }

    save(path, &storage)?;
    println!("The task #{} has deleted.", id);

    Ok(())
}
