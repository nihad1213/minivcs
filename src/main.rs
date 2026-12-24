mod repository;
mod objects;
mod index;
mod commit;
mod diff;
mod refs;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init,

    Add {
        path: String,
    },

    Rm {
        path: String,
    },

    Commit {
        #[arg(short, long)]
        message: String,
    },

    Status,
    Log,
    Diff,
    Branch {
        name: Option<String>,
    },

    Checkout {
        name: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => repository::init()?,
        Commands::Add { path } => index::add(&path)?,
        Commands::Rm { path } => index::remove(&path)?,
        Commands::Commit { message } => commit::create(&message)?,
        Commands::Status => index::status()?,
        Commands::Log => commit::log()?,
        Commands::Diff => diff::show()?,
        Commands::Branch { name } => refs::branch(name.as_deref())?,
        Commands::Checkout { name } => refs::checkout(&name)?,
    }

    Ok(())
}
