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

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => println!("Init command"),
        Commands::Add { path } => println!("Adding: {path}"),
        Commands::Commit { message } => println!("Commit: {message}"),
        Commands::Status => println!("Status command"),
        Commands::Log => println!("Log command"),
        Commands::Diff => println!("Diff command"),
        Commands::Branch => println!("Branch command"),
        Commands::Checkout { name } => println!("Checkout: {name}"),
    }
}