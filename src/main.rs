use clap::{Parser, Subcommand, ValueEnum};

mod backend;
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
        Some(command) => handle_cli(command),
    }
}

fn handle_cli(command: Command) -> gtk::glib::ExitCode {
    match command {
        Command::Theme { mode } => {
            let mode = match mode {
                Some(ThemeMode::Dark) => backend::dconf::Mode::Dark,
                Some(ThemeMode::Light) => backend::dconf::Mode::Light,
                None => backend::dconf::current_mode().other(),
            };
            match backend::dconf::apply(mode, &backend::dconf::ApplyOptions::default()) {
                Ok(()) => {
                    println!("theme: {}", mode.theme());
                    gtk::glib::ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("theme: {err}");
                    gtk::glib::ExitCode::FAILURE
                }
            }
        }
        Command::Setup => {
            for line in backend::setup::apply_all() {
                println!("{line}");
            }
            gtk::glib::ExitCode::SUCCESS
        }
        Command::Clean { dry_run } => {
            let targets = backend::cleaner::scan();
            for target in &targets {
                let count = if target.items > 0 {
                    format!("{:>4} items  ", target.items)
                } else {
                    String::new()
                };
                println!(
                    "{:>10}  {count}{}{}",
                    backend::cleaner::human_size(target.size_bytes),
                    target.name,
                    if target.root { "  (root)" } else { "" }
                );
            }
            if dry_run {
                return gtk::glib::ExitCode::SUCCESS;
            }
            print!("Clean all targets? [y/N] ");
            let _ = std::io::Write::flush(&mut std::io::stdout());
            let mut answer = String::new();
            let _ = std::io::stdin().read_line(&mut answer);
            if matches!(answer.trim(), "y" | "Y" | "yes") {
                let ids: Vec<backend::cleaner::TargetId> = targets.iter().map(|t| t.id).collect();
                backend::cleaner::clean(&ids, &mut |line| println!("{line}"));
            } else {
                println!("cancelled");
            }
            gtk::glib::ExitCode::SUCCESS
        }
        Command::Debloat { preset, dry_run } => {
            println!("debloat: preset={preset:?} dry_run={dry_run} (not implemented yet)");
            gtk::glib::ExitCode::SUCCESS
        }
        Command::Info => {
            println!("info: (not implemented yet)");
            gtk::glib::ExitCode::SUCCESS
        }
        Command::Drivers => {
            println!("drivers: (not implemented yet)");
            gtk::glib::ExitCode::SUCCESS
        }
    }
}
