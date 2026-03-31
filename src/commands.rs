use crate::model::Task;
use crate::store;
use anyhow::{bail, Result};

pub fn add(title: String, labels: Vec<String>) -> Result<()> {
    let mut tasks = store::load()?;
    let id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    let task = Task::new(id, title, labels);
    let label_str = format_labels(&task.labels);
    println!("[{}] {}{}", task.id, task.title, label_str);
    tasks.push(task);
    store::save(&tasks)
}

fn format_labels(labels: &[String]) -> String {
    if labels.is_empty() {
        String::new()
    } else {
        format!("  [{}]", labels.join(", "))
    }
}

pub fn list() -> Result<()> {
    let tasks = store::load()?;
    if tasks.is_empty() {
        println!("No tasks. Add one with: todo add \"<title>\"");
        return Ok(());
    }
    for task in &tasks {
        let mark = if task.done { "x" } else { " " };
        let label_str = format_labels(&task.labels);
        println!("[{}] {}  {}{}", mark, task.id, task.title, label_str);
    }
    Ok(())
}

pub fn done(id: u32) -> Result<()> {
    let mut tasks = store::load()?;
    match tasks.iter_mut().find(|t| t.id == id) {
        Some(task) => {
            task.done = true;
            println!("[x] {}  {}", task.id, task.title);
            store::save(&tasks)
        }
        None => bail!("No task with id {}", id),
    }
}

pub fn remove(id: u32) -> Result<()> {
    let mut tasks = store::load()?;
    let before = tasks.len();
    tasks.retain(|t| t.id != id);
    if tasks.len() == before {
        bail!("No task with id {}", id);
    }
    println!("Removed task {}.", id);
    store::save(&tasks)
}

pub fn clear() -> Result<()> {
    let mut tasks = store::load()?;
    let before = tasks.len();
    tasks.retain(|t| !t.done);
    let removed = before - tasks.len();
    match removed {
        0 => println!("No completed tasks to remove."),
        1 => println!("Removed 1 completed task."),
        n => println!("Removed {} completed tasks.", n),
    }
    store::save(&tasks)
}

#[cfg(test)]
mod tests {
    use crate::model::Task;

    fn make_tasks() -> Vec<Task> {
        vec![
            Task { id: 1, title: "Alpha".into(), done: false, created_at: "".into(), labels: vec![] },
            Task { id: 2, title: "Beta".into(),  done: true,  created_at: "".into(), labels: vec!["work".into()] },
            Task { id: 3, title: "Gamma".into(), done: false, created_at: "".into(), labels: vec![] },
        ]
    }

    #[test]
    fn next_id_is_max_plus_one() {
        let tasks = make_tasks();
        let next = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        assert_eq!(next, 4);
    }

    #[test]
    fn retain_removes_done() {
        let mut tasks = make_tasks();
        tasks.retain(|t| !t.done);
        assert_eq!(tasks.len(), 2);
        assert!(tasks.iter().all(|t| !t.done));
    }

    #[test]
    fn retain_remove_by_id() {
        let mut tasks = make_tasks();
        tasks.retain(|t| t.id != 2);
        assert_eq!(tasks.len(), 2);
        assert!(tasks.iter().all(|t| t.id != 2));
    }

    #[test]
    fn mark_done_by_id() {
        let mut tasks = make_tasks();
        if let Some(t) = tasks.iter_mut().find(|t| t.id == 1) {
            t.done = true;
        }
        assert!(tasks[0].done);
    }
}
