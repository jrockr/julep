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
        /// Skip the confirmation prompt
        #[arg(long)]
        yes: bool,
    },
    /// Re-apply the full MacTahoe look (themes, panel glass, dock, launcher)
    Setup {
        /// Only show the component status
        #[arg(long)]
        check: bool,
        /// Skip the confirmation prompt
        #[arg(long)]
        yes: bool,
    },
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
    Drivers {
        /// Also check for firmware updates (asks for your password)
        #[arg(long)]
        check: bool,
    },
    /// Internal: run a command as root (used by pkexec)
    #[command(name = "__run", hide = true)]
    Run {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        argv: Vec<String>,
    },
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

fn ask(prompt: &str) -> bool {
    print!("{prompt} [y/N] ");
    let _ = std::io::Write::flush(&mut std::io::stdout());
    let mut answer = String::new();
    let _ = std::io::stdin().read_line(&mut answer);
    matches!(answer.trim(), "y" | "Y" | "yes")
}

fn handle_cli(command: Command) -> gtk::glib::ExitCode {
    match command {
        Command::Theme { mode, yes } => {
            let mode = match mode {
                Some(ThemeMode::Dark) => backend::dconf::Mode::Dark,
                Some(ThemeMode::Light) => backend::dconf::Mode::Light,
                None => backend::dconf::current_mode().other(),
            };
            if !yes && !ask(&format!("Apply {}?", mode.theme())) {
                println!("cancelled");
                return gtk::glib::ExitCode::SUCCESS;
            }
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
        Command::Setup { check, yes } => {
            if check {
                for component in backend::setup::check_all() {
                    println!(
                        "[{:<13}] {:<24} {}",
                        component.status.label(),
                        component.name,
                        component.description
                    );
                }
                return gtk::glib::ExitCode::SUCCESS;
            }
            if !yes && !ask("Re-apply the MacTahoe look?") {
                println!("cancelled");
                return gtk::glib::ExitCode::SUCCESS;
            }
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
            let scans = backend::debloat::scan_all();
            match preset {
                None => {
                    for scan in &scans {
                        println!(
                            "{:<10} {:>3} package(s)  {:>10}  {}",
                            scan.id.label(),
                            scan.packages.len(),
                            backend::cleaner::human_size(scan.total_size()),
                            scan.description
                        );
                    }
                }
                Some(label) => {
                    let Some(id) = backend::debloat::PresetId::from_label(&label) else {
                        eprintln!("unknown preset '{label}' - use office, media or bare");
                        return gtk::glib::ExitCode::FAILURE;
                    };
                    let Some(scan) = scans.iter().find(|scan| scan.id == id) else {
                        return gtk::glib::ExitCode::FAILURE;
                    };
                    println!(
                        "{} - {} package(s), {}",
                        scan.name,
                        scan.packages.len(),
                        backend::cleaner::human_size(scan.total_size())
                    );
                    for (package, size) in &scan.packages {
                        println!(
                            "  {:<34} {:>10}",
                            package,
                            backend::cleaner::human_size(*size)
                        );
                    }
                    if !scan.conflicts.is_empty() {
                        eprintln!(
                            "refusing: would remove protected packages: {}",
                            scan.conflicts.join(", ")
                        );
                        return gtk::glib::ExitCode::FAILURE;
                    }
                    if dry_run {
                        return gtk::glib::ExitCode::SUCCESS;
                    }
                    print!("Remove these packages? [y/N] ");
                    let _ = std::io::Write::flush(&mut std::io::stdout());
                    let mut answer = String::new();
                    let _ = std::io::stdin().read_line(&mut answer);
                    if matches!(answer.trim(), "y" | "Y" | "yes") {
                        let packages: Vec<String> =
                            scan.packages.iter().map(|(p, _)| p.clone()).collect();
                        backend::debloat::remove(&packages, &mut |line| println!("{line}"));
                    } else {
                        println!("cancelled");
                    }
                }
            }
            gtk::glib::ExitCode::SUCCESS
        }
        Command::Info => {
            for entry in backend::system::collect() {
                println!("{:<8} {}", format!("{}:", entry.label), entry.value);
            }
            gtk::glib::ExitCode::SUCCESS
        }
        Command::Drivers { check } => {
            for row in backend::drivers::collect() {
                let mark = match row.state {
                    backend::drivers::State::Ok => "ok",
                    backend::drivers::State::Info => "info",
                    backend::drivers::State::Warn => "warn",
                    backend::drivers::State::Missing => "missing",
                };
                println!("[{mark:<7}] {:<22} {}", row.name, row.detail);
            }
            if check {
                backend::drivers::fwupd_check(&mut |line| println!("{line}"));
            }
            gtk::glib::ExitCode::SUCCESS
        }
        Command::Run { argv } => {
            let root = std::fs::metadata("/proc/self")
                .map(|meta| std::os::unix::fs::MetadataExt::uid(&meta) == 0)
                .unwrap_or(false);
            if !root {
                eprintln!("__run is an internal helper and only runs as root");
                return gtk::glib::ExitCode::FAILURE;
            }
            let Some((program, args)) = argv.split_first() else {
                return gtk::glib::ExitCode::FAILURE;
            };
            match std::process::Command::new(program).args(args).status() {
                Ok(status) if status.success() => gtk::glib::ExitCode::SUCCESS,
                _ => gtk::glib::ExitCode::FAILURE,
            }
        }
    }
}
