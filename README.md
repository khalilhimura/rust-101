# todo

A minimal command-line to-do app built in Rust. No accounts, no sync, no UI — just tasks saved to a local file on your machine.

This project was built as a practical intro to Rust: real enough to be useful, simple enough to read and understand end-to-end.

---

## What it does

```
$ todo add "Buy groceries"
[1] Buy groceries

$ todo add "Write README"
[2] Write README

$ todo list
[ ] 1  Buy groceries
[ ] 2  Write README

$ todo done 1
[x] 1  Buy groceries

$ todo clear
Removed 1 completed task.

$ todo list
[ ] 2  Write README
```

Tasks are saved to `~/.todo/tasks.json` and persist between terminal sessions.

---

## Prerequisites

You need Rust installed. If you don't have it yet:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

This installs `rustup` (the Rust toolchain manager), `cargo` (the build tool and package manager), and the Rust compiler. You only need to do this once.

Verify it worked:

```bash
rustc --version
cargo --version
```

---

## Installation

Clone the repo and build a release binary:

```bash
git clone <repo-url>
cd rust-101
cargo build --release
```

The compiled binary will be at `./target/release/todo`.

**Optional — make it available system-wide:**

```bash
# Copy to a directory that's on your PATH
cp target/release/todo /usr/local/bin/todo
```

Now you can run `todo` from anywhere.

---

## Usage

| Command | What it does |
|---|---|
| `todo` | List all tasks (same as `todo list`) |
| `todo add "<title>"` | Add a new task |
| `todo list` | List all tasks |
| `todo done <id>` | Mark a task as complete |
| `todo remove <id>` | Delete a task permanently |
| `todo clear` | Remove all completed tasks |
| `todo --help` | Show help |

---

## Project structure

```
src/
  main.rs       — CLI entry point, command parsing (clap)
  commands.rs   — Logic for each command (add, list, done, remove, clear)
  model.rs      — Task struct definition
  store.rs      — Read/write tasks.json
```

The app is intentionally small. Each file has one clear responsibility. If you're learning Rust, reading these files top-to-bottom is a good way to see how a real (if tiny) Rust project fits together.

---

## How the code works

A quick tour of the Rust concepts used, in case you're learning as you go:

**`model.rs` — structs and derives**
```rust
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
    pub created_at: String,
}
```
`#[derive(...)]` automatically generates common trait implementations. `Serialize`/`Deserialize` come from the `serde` crate and let the struct be converted to/from JSON with no manual code.

**`store.rs` — file I/O and error handling**
```rust
pub fn load() -> Result<Vec<Task>> { ... }
pub fn save(tasks: &[Task]) -> Result<()> { ... }
```
`Result<T>` is how Rust handles errors — there are no exceptions. The `?` operator propagates errors up the call stack automatically. `anyhow::Result` is a convenient wrapper that accepts any error type.

**`commands.rs` — ownership and iteration**
```rust
let mut tasks = store::load()?;
tasks.retain(|t| !t.done);   // keep only incomplete tasks
```
`Vec::retain` takes a closure (an anonymous function) and keeps only elements where it returns `true`. The `|t|` syntax defines the closure's argument.

**`main.rs` — pattern matching**
```rust
match cli.command.unwrap_or(Command::List) {
    Command::Add { title } => commands::add(title),
    Command::List          => commands::list(),
    ...
}
```
`match` in Rust is exhaustive — the compiler forces you to handle every possible case. This is one of Rust's most powerful features for writing correct code.

---

## Running tests

```bash
cargo test
```

To run a single test by name:

```bash
cargo test retain_removes_done
```

Tests live at the bottom of `src/commands.rs`, inside a `#[cfg(test)]` module. The `#[cfg(test)]` attribute means that block is only compiled when running tests — it doesn't end up in your release binary.

---

## Dependencies

| Crate | Purpose |
|---|---|
| `clap` | Parse CLI arguments and subcommands |
| `serde` + `serde_json` | Serialize/deserialize tasks to JSON |
| `chrono` | Generate ISO 8601 timestamps |
| `anyhow` | Ergonomic error handling |

Rust calls third-party libraries **crates**. They're declared in `Cargo.toml` and downloaded automatically by `cargo build`. The compiled output is always a single binary — users of your tool don't need any of these crates installed.

---

## Further reading

- [The Rust Book](https://doc.rust-lang.org/book/) — the official intro, free online
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — learn by reading short annotated snippets
- [clap docs](https://docs.rs/clap) — CLI parsing
- [serde docs](https://serde.rs) — serialization
