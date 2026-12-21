use clap::{Parser, Subcommand, ValueEnum};

mod gui;
mod pages;

/// Julep - a Mac-inspired desktop toolbox for Linux Mint.
#[derive(Parser)]
#[command(name = "julep", version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Switch the mac theme between dark and light
    Theme {
        /// dark, light, or omit to toggle
        mode: Option<ThemeMode>,
    },
    /// Re-apply the full MacTahoe look (themes, panel glass, dock, launcher)
    Setup,
    /// Clean the system (apt, journal, caches, flatpak, brew)
    Clean {
        /// Only show what would be removed
        #[arg(long)]
        dry_run: bool,
    },
    /// Remove optional software using a preset
    Debloat {
        /// office, media, or bare
        #[arg(long)]
        preset: Option<String>,
        /// Only show what would be removed
        #[arg(long)]
        dry_run: bool,
    },
    /// Show system information
    Info,
    /// Show driver and update status
    Drivers,
}

#[derive(Clone, Copy, ValueEnum)]
enum ThemeMode {
    Dark,
    Light,
}

fn main() -> gtk::glib::ExitCode {
    let cli = Cli::parse();
    match cli.command {
        None => gui::run(),
        Some(command) => {
            handle_cli(command);
            gtk::glib::ExitCode::SUCCESS
        }
    }
}

fn handle_cli(command: Command) {
    match command {
        Command::Theme { mode } => match mode {
            Some(ThemeMode::Dark) => println!("theme: dark (not implemented yet)"),
            Some(ThemeMode::Light) => println!("theme: light (not implemented yet)"),
            None => println!("theme: toggle (not implemented yet)"),
        },
        Command::Setup => println!("setup: (not implemented yet)"),
        Command::Clean { dry_run } => {
            println!("clean: dry_run={dry_run} (not implemented yet)")
        }
        Command::Debloat { preset, dry_run } => {
            println!("debloat: preset={preset:?} dry_run={dry_run} (not implemented yet)")
        }
        Command::Info => println!("info: (not implemented yet)"),
        Command::Drivers => println!("drivers: (not implemented yet)"),
    }
}
