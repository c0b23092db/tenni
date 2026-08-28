mod config;
use config::load_config;
mod command;
use command::ls::check_rule;
use command::{process_match, process_move};

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Config File Path
    #[arg(long, value_name = "path")]
    config: Option<PathBuf>,
    /// Subcommands for additional functionalities
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Show Register Rule
    #[command(arg_required_else_help = false)]
    Ls {
        /// Rule names to show in detail
        #[arg(value_name = "rule")]
        rules: Option<Vec<String>>,
    },
    /// Move files along the rule
    Move {
        /// Rule names to move
        #[arg(value_name = "rule")]
        rules: Option<Vec<String>>,
    },
    /// Show files that match the pattern
    Match {
        /// Rule names to match
        #[arg(value_name = "rule")]
        rules: Option<Vec<String>>,
    },
    /// Debug: Show Load Config File
    #[command(hide = true)]
    ColonSharpQuestion,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let config = load_config(&args.config)?;
    match args.command {
        Some(Command::Ls { rules }) => check_rule(&config, rules),
        Some(Command::Move { rules }) => process_move(&config, rules)?,
        Some(Command::Match { rules }) => process_match(&config, rules)?,
        Some(Command::ColonSharpQuestion) => println!("{:#?}", config),
        None => process_move(&config, None)?,
    }
    Ok(())
}
