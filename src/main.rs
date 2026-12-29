mod cli;
mod generator;
mod initializr;
mod metadata;
mod model;

#[cfg(feature = "tui")]
mod tui;

#[cfg(feature = "web")]
mod web;

#[cfg(feature = "gui")]
mod gui;

use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    let result: Result<(), String> = match cli.command {
        None => launch_tui(),
        Some(Commands::Tui) => launch_tui(),
        Some(Commands::New(args)) => cli::run_new(args),
        Some(Commands::Deps { query }) => {
            cli::run_deps(query);
            Ok(())
        }
        Some(Commands::Sync) => cli::run_sync(),
        Some(Commands::Web { port, no_open }) => launch_web(port, no_open),
        Some(Commands::Gui) => launch_gui(),
    };

    if let Err(err) = result {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}

fn launch_tui() -> Result<(), String> {
    #[cfg(feature = "tui")]
    {
        tui::run_tui()
    }
    #[cfg(not(feature = "tui"))]
    {
        Err("TUI feature is not enabled in this build.".to_string())
    }
}

fn launch_web(port: u16, no_open: bool) -> Result<(), String> {
    #[cfg(feature = "web")]
    {
        web::run_web(port, no_open)
    }
    #[cfg(not(feature = "web"))]
    {
        let _ = (port, no_open);
        Err("Web UI feature is not enabled in this build.".to_string())
    }
}

fn launch_gui() -> Result<(), String> {
    #[cfg(feature = "gui")]
    {
        gui::run_gui()
    }
    #[cfg(not(feature = "gui"))]
    {
        Err("Desktop GUI feature is not enabled in this build.".to_string())
    }
}
