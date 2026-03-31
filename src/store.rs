use crate::model::Task;
use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

fn store_path() -> PathBuf {
    let dir = dirs_next();
    fs::create_dir_all(&dir).ok();
    dir.join("tasks.json")
}

fn dirs_next() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".todo")
}

pub fn load() -> Result<Vec<Task>> {
    let path = store_path();
    if !path.exists() {
        return Ok(vec![]);
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    let tasks = serde_json::from_str(&content)
        .with_context(|| "Failed to parse tasks.json")?;
    Ok(tasks)
}

pub fn save(tasks: &[Task]) -> Result<()> {
    let path = store_path();
    let content = serde_json::to_string_pretty(tasks)?;
    fs::write(&path, content)
        .with_context(|| format!("Failed to write {}", path.display()))?;
    Ok(())
}
