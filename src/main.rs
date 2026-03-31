mod commands;
mod model;
mod store;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "todo", about = "A minimal to-do list", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Add a new task
    Add {
        title: String,
        /// One or more labels (repeatable: --label work --label urgent)
        #[arg(short, long)]
        label: Vec<String>,
    },
    /// List all tasks (default)
    List,
    /// Mark a task as complete
    Done { id: u32 },
    /// Delete a task
    Remove { id: u32 },
    /// Remove all completed tasks
    Clear,
}

fn main() {
    let cli = Cli::parse();
    let result = match cli.command.unwrap_or(Command::List) {
        Command::Add { title, label } => commands::add(title, label),
        Command::List => commands::list(),
        Command::Done { id } => commands::done(id),
        Command::Remove { id } => commands::remove(id),
        Command::Clear => commands::clear(),
    };
    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
