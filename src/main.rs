use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::{
    cmd::{add, list, remove, update},
    priority::Priority,
    status::Status,
    storage::storage_path,
};

mod cmd;
mod priority;
mod status;
mod storage;
mod task;

#[derive(Parser)]
#[command(name = "todo", version, about = "Simple task manager")]
struct Cli {
    #[arg(long, global = true)]
    file: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        title: String,
        #[arg(short, long, value_enum, default_value_t = Priority::Medium)]
        priority: Priority,
        #[arg(short, long, value_enum, default_value_t = Status::Pending)]
        status: Status,
    },
    List {
        #[arg(short, long, value_enum)]
        priority: Option<Priority>,
        #[arg(short, long, value_enum)]
        status: Option<Status>,
    },
    Update {
        id: u32,
        #[arg(short, long, value_enum)]
        priority: Option<Priority>,
        #[arg(short, long, value_enum)]
        status: Option<Status>,
    },
    Remove {
        id: u32,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let path = storage_path(&cli.file)?;

    match cli.command {
        Commands::Add {
            title,
            priority,
            status,
        } => add(&path, title, priority, status),
        Commands::List { priority, status } => list(&path, priority, status),
        Commands::Update {
            id,
            priority,
            status,
        } => update(&path, id, priority, status),
        Commands::Remove { id } => remove(&path, id),
    }
}
