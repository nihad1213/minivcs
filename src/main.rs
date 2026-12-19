mod repository;
mod objects;
mod index;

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
    Commit {
        #[arg(short, long)]
        message: String,
    },
    Status,
    Log,
    Diff,
    Branch,
    Checkout {
        name: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => repository::init()?,
        Commands::Add { path } => index::add(&path)?,
        Commands::Commit { message } => println!("Commit: {message}"),
        Commands::Status => {
            let root = repository::find_root()?;
            println!("Repository: {}", root.display());
        },
        Commands::Log => println!("Log command"),
        Commands::Diff => println!("Diff command"),
        Commands::Branch => println!("Branch command"),
        Commands::Checkout { name } => println!("Checkout: {name}"),
    }

    Ok(())
}