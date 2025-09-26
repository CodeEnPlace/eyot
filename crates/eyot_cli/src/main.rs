use std::path::PathBuf;

use clap::{CommandFactory, Parser, Subcommand};
use eyot_lib::Flags;

/// React islands, some assembly required
#[derive(Parser)]
#[command(name = "eyot", version, about)]
struct Cli {
    /// path to the config file
    #[arg(short, long, global = true, default_value = "./eyot.config.toml")]
    config: PathBuf,
    /// bundle for production
    #[arg(short, long, global = true)]
    production: bool,
    /// enable more logs
    #[arg(short, long, global = true)]
    verbose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// create the eyot.config.toml file for your project
    Init,
    /// build just the codegened files
    Codegen,
    /// build the whole project
    Build,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let flags = Flags { production: cli.production, verbose: cli.verbose };
    let config = std::env::current_dir().expect("cwd").join(&cli.config);
    let result = match cli.command {
        Command::Init => eyot_lib::init::init(&config),
        Command::Codegen => eyot_lib::codegen::codegen(&config, flags).await,
        Command::Build => eyot_lib::build(&config, flags).await,
    };
    if let Err(err) = result {
        eprintln!("{err:?}");
        Cli::command().print_help().ok();
        std::process::exit(1);
    }
}
