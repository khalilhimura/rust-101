# PRD: Rust To-Do App

## Overview

A command-line to-do application written in Rust. Minimalist, fast, and local — no accounts, no sync, no noise.

---

## Goals

- Learn idiomatic Rust through a real, usable project
- Ship a working CLI tool with persistent storage
- Keep the UX simple: one command to do anything

---

## User Stories

| As a user, I want to...                          | So that...                              |
|--------------------------------------------------|-----------------------------------------|
| Add a task from the terminal                     | I can quickly capture what I need to do |
| List all pending tasks                           | I can see what's left                   |
| Mark a task as done                              | I can track progress                    |
| Delete a task                                    | I can remove irrelevant items           |
| See tasks persist between terminal sessions      | I don't lose my list                    |

---

## CLI Interface

```
todo <command> [args]

Commands:
  add <title>     Add a new task
  list            List all tasks (default if no command given)
  done <id>       Mark task as complete
  remove <id>     Delete a task
  clear           Remove all completed tasks
```

### Example Session

```
$ todo add "Buy groceries"
[1] Buy groceries

$ todo add "Write Rust PRD"
[2] Write Rust PRD

$ todo list
[ ] 1  Buy groceries
[ ] 2  Write Rust PRD

$ todo done 1
[x] 1  Buy groceries

$ todo list
[x] 1  Buy groceries
[ ] 2  Write Rust PRD

$ todo clear
Removed 1 completed task.

$ todo list
[ ] 1  Write Rust PRD
```

---

## Data Model

Each task has:

| Field       | Type     | Notes                        |
|-------------|----------|------------------------------|
| `id`        | `u32`    | Auto-incrementing            |
| `title`     | `String` | Required, non-empty          |
| `done`      | `bool`   | Defaults to `false`          |
| `created_at`| `String` | ISO 8601 timestamp           |

---

## Storage

- Persist tasks to a local JSON file at `~/.todo/tasks.json`
- Read on startup, write after every mutation
- No external database required

---

## Tech Stack

| Concern        | Choice                                      |
|----------------|---------------------------------------------|
| Language       | Rust (stable)                               |
| CLI parsing    | `clap` (derive API)                         |
| Serialization  | `serde` + `serde_json`                      |
| Time           | `chrono`                                    |
| Error handling | `anyhow`                                    |

---

## Out of Scope

- TUI / interactive mode
- Due dates, priorities, or tags
- Multiple lists or projects
- Sync, cloud backup, or sharing
- Color themes or configuration

---

## Success Criteria

- All five commands work correctly end-to-end
- Tasks persist across terminal sessions
- `cargo clippy` passes with no warnings
- Core logic covered by unit tests (`cargo test`)
