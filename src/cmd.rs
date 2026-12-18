use anyhow::{Context, Result};
use chrono::Local;
use std::path::PathBuf;

use crate::{
    priority::Priority,
    status::Status,
    storage::{load, save},
    task::{Task, format_task},
};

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

    println!("The task has been added #{}: '{}'", id, title);
    Ok(())
}

pub fn list(path: &PathBuf, priority: Option<Priority>, status: Option<Status>) -> Result<()> {
    let storage = load(path)?;
    let tasks: Vec<&Task> = storage
        .tasks
        .iter()
        .filter(|task| {
            status.is_none_or(|s| task.status == s) && priority.is_none_or(|p| task.priority == p)
        })
        .collect();

    if tasks.is_empty() {
        println!("There are no tasks.");
        return Ok(());
    }

    println!(
        "{}",
        format_task("ID", "Priority", "Status", "Created", "Description")
    );
    println!("{}", "-".repeat(80));

    for t in tasks {
        let created = t.created_at.format("%Y-%m-%d %H:%M").to_string();

        println!(
            "{}",
            format_task(
                &t.id.to_string(),
                &t.priority.to_string(),
                &t.status.to_string(),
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
        println!("There are no options for updating.");
        return Ok(());
    }

    let mut storage = load(path)?;
    let task = storage
        .tasks
        .iter_mut()
        .find(|task| task.id == id)
        .with_context(|| format!("The task #{} was not found.", id))?;

    task.status = status.unwrap_or(task.status);
    task.priority = priority.unwrap_or(task.priority);

    save(path, &storage)?;
    println!("The task #{id} has been updated.");

    Ok(())
}

pub fn remove(path: &PathBuf, id: u32) -> Result<()> {
    let mut storage = load(path)?;
    let before = storage.tasks.len();

    storage.tasks.retain(|task| task.id != id);
    if storage.tasks.len() == before {
        anyhow::bail!("The task #{} was not found.", id);
    }

    save(path, &storage)?;
    println!("The task #{} has been deleted.", id);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::priority::Priority;
    use crate::status::Status;
    use crate::storage::load;
    use rstest::*;
    use tempfile::tempdir;

    #[fixture]
    fn tasks_file() -> (tempfile::TempDir, PathBuf) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");

        (dir, path)
    }

    #[fixture]
    fn populated(tasks_file: (tempfile::TempDir, PathBuf)) -> (tempfile::TempDir, PathBuf) {
        let (dir, path) = tasks_file;
        add(&path, "A".into(), Priority::High, Status::Pending).unwrap();
        add(&path, "B".into(), Priority::Low, Status::Done).unwrap();
        add(&path, "C".into(), Priority::High, Status::Done).unwrap();

        (dir, path)
    }

    #[rstest]
    fn add_creates_task_and_increments_id(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;

        add(&path, "Buy milk".into(), Priority::High, Status::Pending).unwrap();
        add(&path, "Buy bread".into(), Priority::Low, Status::Pending).unwrap();

        let storage = load(&path).unwrap();
        assert_eq!(storage.tasks.len(), 2);
        assert_eq!(storage.tasks[0].id, 1);
        assert_eq!(storage.tasks[1].id, 2);
        assert_eq!(storage.next_id, 3);
    }

    #[rstest]
    #[case::no_filter(None, None, 3)]
    #[case::high_only(Some(Priority::High), None, 2)]
    #[case::done_only(None, Some(Status::Done), 2)]
    #[case::high_and_done(Some(Priority::High), Some(Status::Done), 1)]
    #[case::low_and_pending(Some(Priority::Low), Some(Status::Pending), 0)]
    fn list_filters(
        populated: (tempfile::TempDir, PathBuf),
        #[case] priority: Option<Priority>,
        #[case] status: Option<Status>,
        #[case] expected_count: usize,
    ) {
        let (_dir, path) = populated;
        let storage = load(&path).unwrap();

        let filtered: Vec<_> = storage
            .tasks
            .iter()
            .filter(|t| {
                priority.is_none_or(|p| t.priority == p) && status.is_none_or(|s| t.status == s)
            })
            .collect();

        assert_eq!(filtered.len(), expected_count);
    }

    #[rstest]
    fn list_empty_returns_ok(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;
        assert!(list(&path, None, None).is_ok());
    }

    #[rstest]
    #[case::priority_only(Some(Priority::High), None, Priority::High, Status::Pending)]
    #[case::status_only(None, Some(Status::Done), Priority::Medium, Status::Done)]
    #[case::both(Some(Priority::High), Some(Status::Done), Priority::High, Status::Done)]
    #[case::neither(None, None, Priority::Medium, Status::Pending)]
    fn update_combinations(
        tasks_file: (tempfile::TempDir, PathBuf),
        #[case] priority: Option<Priority>,
        #[case] status: Option<Status>,
        #[case] expected_priority: Priority,
        #[case] expected_status: Status,
    ) {
        let (_dir, path) = tasks_file;
        add(&path, "Task".into(), Priority::Medium, Status::Pending).unwrap();

        update(&path, 1, priority, status).unwrap();

        let storage = load(&path).unwrap();
        assert_eq!(storage.tasks[0].priority, expected_priority);
        assert_eq!(storage.tasks[0].status, expected_status);
    }

    #[rstest]
    fn update_missing_id_returns_error(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;
        add(&path, "Task".into(), Priority::Medium, Status::Pending).unwrap();

        let err = update(&path, 999, Some(Priority::High), None).unwrap_err();
        assert!(err.to_string().contains("999"));
    }

    #[rstest]
    fn remove_deletes_task(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;
        add(&path, "A".into(), Priority::Low, Status::Pending).unwrap();
        add(&path, "B".into(), Priority::Low, Status::Pending).unwrap();

        remove(&path, 1).unwrap();

        let storage = load(&path).unwrap();
        assert_eq!(storage.tasks.len(), 1);
        assert_eq!(storage.tasks[0].id, 2);
    }

    #[rstest]
    fn remove_missing_id_returns_error(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;
        add(&path, "A".into(), Priority::Low, Status::Pending).unwrap();

        let err = remove(&path, 42).unwrap_err();
        assert!(err.to_string().contains("42"));
    }

    #[rstest]
    fn remove_keeps_next_id_monotonic(tasks_file: (tempfile::TempDir, PathBuf)) {
        let (_dir, path) = tasks_file;
        add(&path, "A".into(), Priority::Low, Status::Pending).unwrap();
        add(&path, "B".into(), Priority::Low, Status::Pending).unwrap();
        remove(&path, 2).unwrap();
        add(&path, "C".into(), Priority::Low, Status::Pending).unwrap();

        let storage = load(&path).unwrap();
        let ids: Vec<u32> = storage.tasks.iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![1, 3]);
    }
}
