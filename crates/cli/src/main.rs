mod cli;
mod commands;
mod git;
mod ui;
mod updater;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use cli::{Cli, Command};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .without_time()
        .init();

    let cli = Cli::parse();
    if let Some(updated_exe) = updater::check_and_update().await
        && let Some(code) = updater::relaunch(&updated_exe)
    {
        std::process::exit(code);
    }

    match cli.command {
        Some(Command::Login(args)) => {
            ui::print_compact_header();
            commands::login::run(args).await
        }
        Some(Command::Logout) => {
            ui::print_compact_header();
            commands::logout::run()
        }
        Some(Command::Init) => {
            ui::print_compact_header();
            commands::init::run().await
        }
        Some(Command::Status) => {
            ui::print_compact_header();
            commands::status::run().await
        }
        Some(Command::Doctor) => {
            ui::print_compact_header();
            commands::doctor::run().await
        }
        Some(Command::Targets) => {
            ui::print_compact_header();
            commands::targets::run().await
        }
        Some(Command::Publish(args)) => {
            if !args.json {
                ui::print_compact_header();
            }
            commands::publish::run(args).await
        }
        Some(Command::Inspect(args)) => {
            if !args.json {
                ui::print_compact_header();
            }
            commands::inspect::run(args)
        }
        Some(Command::Changelog(args)) => {
            if args.output.is_some() {
                ui::print_compact_header();
            }
            commands::changelog::run(args)
        }
        Some(Command::Releases(args)) => {
            if !args.json {
                ui::print_compact_header();
            }
            commands::releases::run(args).await
        }
        Some(Command::History(args)) => {
            if !args.json {
                ui::print_compact_header();
            }
            commands::history::run(args)
        }
        Some(Command::Validate(args)) => {
            ui::print_compact_header();
            commands::validate::run(args).await
        }
        Some(Command::Completions(args)) => commands::completions::run(args),
        None => commands::interactive::run().await,
    }
}
