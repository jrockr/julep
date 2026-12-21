use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use gtk::glib;

use crate::backend::pkexec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetId {
    AptCache,
    AutoRemove,
    Journal,
    UserCache,
    Thumbnails,
    BrewCache,
}

pub struct ScanResult {
    pub id: TargetId,
    pub name: &'static str,
    pub description: String,
    pub size_bytes: u64,
    pub items: usize,
    pub root: bool,
}

const CACHE_MAX_AGE: Duration = Duration::from_secs(7 * 24 * 3600);

// ---------------------------------------------------------------- scanning
fn dir_size(path: &Path) -> (u64, usize) {
    let mut bytes = 0u64;
    let mut items = 0usize;
    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            let (b, i) = dir_size(&entry.path());
            bytes += b;
            items += i;
        } else if file_type.is_file()
            && let Ok(meta) = entry.metadata()
        {
            bytes += meta.len();
            items += 1;
        }
    }
    (bytes, items)
}

fn old_files(path: &Path, cutoff: SystemTime) -> (u64, usize) {
    let mut bytes = 0u64;
    let mut items = 0usize;
    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            let (b, i) = old_files(&entry.path(), cutoff);
            bytes += b;
            items += i;
        } else if file_type.is_file()
            && let Ok(meta) = entry.metadata()
            && meta.modified().map(|m| m < cutoff).unwrap_or(false)
        {
            bytes += meta.len();
            items += 1;
        }
    }
    (bytes, items)
}

fn autoremove_packages() -> Vec<String> {
    let Ok(output) = Command::new("apt-get").args(["-s", "autoremove"]).output() else {
        return Vec::new();
    };
    parse_removal_list(&String::from_utf8_lossy(&output.stdout))
}

pub(crate) fn parse_removal_list(simulation: &str) -> Vec<String> {
    let mut packages = Vec::new();
    let mut in_list = false;
    for line in simulation.lines() {
        if line.starts_with("The following packages will be REMOVED") {
            in_list = true;
            continue;
        }
        if in_list {
            if !line.starts_with(' ') {
                break;
            }
            packages.extend(line.split_whitespace().map(str::to_string));
        }
    }
    packages
}

fn package_size(packages: &[String]) -> u64 {
    if packages.is_empty() {
        return 0;
    }
    let Ok(output) = Command::new("dpkg-query")
        .args(["-W", "-f=${Installed-Size}\n"])
        .args(packages)
        .output()
    else {
        return 0;
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().parse::<u64>().ok())
        .sum::<u64>()
        * 1024
}

fn journal_bytes() -> u64 {
    let Ok(output) = Command::new("journalctl").arg("--disk-usage").output() else {
        return 0;
    };
    parse_journal_usage(&String::from_utf8_lossy(&output.stdout))
}

fn parse_journal_usage(text: &str) -> u64 {
    let Some(pos) = text.find("take up ") else {
        return 0;
    };
    let rest = &text[pos + "take up ".len()..];
    let token: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '.')
        .collect();
    parse_human_size(&token).unwrap_or(0)
}

pub fn parse_human_size(text: &str) -> Option<u64> {
    let text = text.trim();
    let (number, multiplier) = match text.chars().last()? {
        'K' | 'k' => (&text[..text.len() - 1], 1024u64),
        'M' | 'm' => (&text[..text.len() - 1], 1024 * 1024),
        'G' | 'g' => (&text[..text.len() - 1], 1024 * 1024 * 1024),
        'T' | 't' => (&text[..text.len() - 1], 1024 * 1024 * 1024 * 1024),
        'B' | 'b' => (&text[..text.len() - 1], 1),
        _ => (text, 1),
    };
    number
        .trim()
        .parse::<f64>()
        .ok()
        .map(|value| (value * multiplier as f64) as u64)
}

pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn brew_cache() -> PathBuf {
    Command::new("brew")
        .arg("--cache")
        .output()
        .ok()
        .map(|out| PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()))
        .filter(|path| path.exists())
        .unwrap_or_else(|| glib::home_dir().join(".cache/Homebrew"))
}

fn running_processes() -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let pid = entry.file_name().to_string_lossy().into_owned();
            if pid.chars().all(|c| c.is_ascii_digit())
                && let Ok(comm) = fs::read_to_string(entry.path().join("comm"))
            {
                names.push(comm.trim().to_lowercase());
            }
        }
    }
    names
}

/// A cache directory is in use when its name belongs to a running app.
pub(crate) fn cache_in_use(name: &str, processes: &[String]) -> bool {
    let name = name.to_lowercase();
    processes
        .iter()
        .any(|process| !process.is_empty() && name.contains(process.as_str()))
}

fn user_cache_size(cutoff: SystemTime) -> (u64, usize) {
    let processes = running_processes();
    let mut bytes = 0u64;
    let mut items = 0usize;
    let Ok(entries) = fs::read_dir(glib::home_dir().join(".cache")) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            if cache_in_use(&entry.file_name().to_string_lossy(), &processes) {
                continue;
            }
            let (b, i) = old_files(&entry.path(), cutoff);
            bytes += b;
            items += i;
        } else if file_type.is_file()
            && let Ok(meta) = entry.metadata()
            && meta.modified().map(|m| m < cutoff).unwrap_or(false)
        {
            bytes += meta.len();
            items += 1;
        }
    }
    (bytes, items)
}

fn clean_user_cache(cutoff: SystemTime) -> (u64, usize) {
    let processes = running_processes();
    let mut bytes = 0u64;
    let mut items = 0usize;
    let Ok(entries) = fs::read_dir(glib::home_dir().join(".cache")) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            if cache_in_use(&entry.file_name().to_string_lossy(), &processes) {
                continue;
            }
            let (b, i) = remove_old_files(&entry.path(), cutoff);
            bytes += b;
            items += i;
        } else if file_type.is_file()
            && let Ok(meta) = entry.metadata()
            && meta.modified().map(|m| m < cutoff).unwrap_or(false)
            && fs::remove_file(entry.path()).is_ok()
        {
            bytes += meta.len();
            items += 1;
        }
    }
    (bytes, items)
}

pub fn scan() -> Vec<ScanResult> {
    let mut results = Vec::new();

    let (apt_bytes, apt_items) = dir_size(Path::new("/var/cache/apt/archives"));
    results.push(ScanResult {
        id: TargetId::AptCache,
        name: "APT cache",
        description: "downloaded .deb files".into(),
        size_bytes: apt_bytes,
        items: apt_items,
        root: true,
    });

    let auto = autoremove_packages();
    results.push(ScanResult {
        id: TargetId::AutoRemove,
        name: "Unused packages",
        description: format!("{} package(s) autoremovable", auto.len()),
        size_bytes: package_size(&auto),
        items: auto.len(),
        root: true,
    });

    let journal = journal_bytes();
    results.push(ScanResult {
        id: TargetId::Journal,
        name: "Journal logs",
        description: "vacuum to the last 2 weeks".into(),
        size_bytes: journal,
        items: 1,
        root: true,
    });

    let cutoff = SystemTime::now()
        .checked_sub(CACHE_MAX_AGE)
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let (cache_bytes, cache_items) = user_cache_size(cutoff);
    results.push(ScanResult {
        id: TargetId::UserCache,
        name: "User cache",
        description: "~/.cache files older than 7 days".into(),
        size_bytes: cache_bytes,
        items: cache_items,
        root: false,
    });

    let (thumb_bytes, thumb_items) = dir_size(&glib::home_dir().join(".cache/thumbnails"));
    results.push(ScanResult {
        id: TargetId::Thumbnails,
        name: "Thumbnails",
        description: "~/.cache/thumbnails - regenerated on demand".into(),
        size_bytes: thumb_bytes,
        items: thumb_items,
        root: false,
    });

    let cache = brew_cache();
    let (brew_bytes, brew_items) = dir_size(&cache);
    results.push(ScanResult {
        id: TargetId::BrewCache,
        name: "Homebrew cache",
        description: format!("brew cleanup · {}", cache.display()),
        size_bytes: brew_bytes,
        items: brew_items,
        root: false,
    });

    results
}

// ---------------------------------------------------------------- cleaning
pub struct CleanSummary {
    pub bytes: u64,
}

fn cache_cutoff() -> SystemTime {
    SystemTime::now()
        .checked_sub(CACHE_MAX_AGE)
        .unwrap_or(SystemTime::UNIX_EPOCH)
}

fn target_size(id: TargetId) -> u64 {
    match id {
        TargetId::AptCache => dir_size(Path::new("/var/cache/apt/archives")).0,
        TargetId::AutoRemove => package_size(&autoremove_packages()),
        TargetId::Journal => journal_bytes(),
        TargetId::UserCache => user_cache_size(cache_cutoff()).0,
        TargetId::Thumbnails => dir_size(&glib::home_dir().join(".cache/thumbnails")).0,
        TargetId::BrewCache => dir_size(&brew_cache()).0,
    }
}

pub fn recovered(before: u64, after: u64) -> u64 {
    before.saturating_sub(after)
}

pub fn clean(ids: &[TargetId], log: &mut dyn FnMut(String)) -> CleanSummary {
    let mut bytes = 0u64;
    for id in ids {
        let before = target_size(*id);
        match id {
            TargetId::AptCache => run_root(&["apt-get", "clean"], log),
            TargetId::AutoRemove => run_root(&["apt-get", "autoremove", "--purge", "-y"], log),
            TargetId::Journal => run_root(&["journalctl", "--vacuum-time=2weeks"], log),
            TargetId::UserCache => {
                let (bytes, removed) = clean_user_cache(cache_cutoff());
                log(format!(
                    "user cache: removed {removed} files ({})",
                    human_size(bytes)
                ));
            }
            TargetId::Thumbnails => {
                let (bytes, removed) = remove_contents(&glib::home_dir().join(".cache/thumbnails"));
                log(format!(
                    "thumbnails: removed {removed} files ({})",
                    human_size(bytes)
                ));
            }
            TargetId::BrewCache => {
                let brew = if Path::new("/home/linuxbrew/.linuxbrew/bin/brew").exists() {
                    "/home/linuxbrew/.linuxbrew/bin/brew"
                } else {
                    "brew"
                };
                run_user(&[brew, "cleanup", "-s"], log);
            }
        }
        bytes += recovered(before, target_size(*id));
    }
    log(format!("recovered {}", human_size(bytes)));
    CleanSummary { bytes }
}

fn run_root(argv: &[&str], log: &mut dyn FnMut(String)) {
    log(format!("$ sudo {}", argv.join(" ")));
    match pkexec::run(argv) {
        Ok(text) if !text.is_empty() => {
            for line in text.lines().take(6) {
                log(line.to_string());
            }
        }
        Ok(_) => log("done".into()),
        Err(err) => log(format!("FAILED: {err}")),
    }
}

fn run_user(argv: &[&str], log: &mut dyn FnMut(String)) {
    log(format!("$ {}", argv.join(" ")));
    match Command::new(argv[0]).args(&argv[1..]).output() {
        Ok(output) => {
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
            for line in lines.iter().rev().take(4).rev() {
                log(line.to_string());
            }
            if !output.status.success() {
                log(format!("exit {:?}", output.status.code()));
            }
        }
        Err(err) => log(format!("FAILED: {err}")),
    }
}

fn remove_old_files(path: &Path, cutoff: SystemTime) -> (u64, usize) {
    let mut bytes = 0u64;
    let mut removed = 0usize;
    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let entry_path = entry.path();
        if file_type.is_dir() {
            let (b, r) = remove_old_files(&entry_path, cutoff);
            bytes += b;
            removed += r;
            let _ = fs::remove_dir(&entry_path); // only succeeds when empty
        } else if file_type.is_file()
            && let Ok(meta) = entry.metadata()
            && meta.modified().map(|m| m < cutoff).unwrap_or(false)
            && fs::remove_file(&entry_path).is_ok()
        {
            bytes += meta.len();
            removed += 1;
        }
    }
    (bytes, removed)
}

fn remove_contents(path: &Path) -> (u64, usize) {
    let mut bytes = 0u64;
    let mut removed = 0usize;
    let Ok(entries) = fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let entry_path = entry.path();
        if file_type.is_dir() {
            let (b, i) = dir_size(&entry_path);
            if fs::remove_dir_all(&entry_path).is_ok() {
                bytes += b;
                removed += i;
            }
        } else if file_type.is_file()
            && let Ok(meta) = entry.metadata()
            && fs::remove_file(&entry_path).is_ok()
        {
            bytes += meta.len();
            removed += 1;
        }
    }
    (bytes, removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_dirs_of_running_apps_are_skipped() {
        let processes = vec!["firefox".to_string(), "plank".to_string()];
        assert!(!cache_in_use("mozilla", &processes));
        assert!(cache_in_use("firefox", &processes));
        assert!(cache_in_use("firefox-something", &processes));
        assert!(!cache_in_use("pip", &processes));
        assert!(!cache_in_use("anything", &[]));
    }

    #[test]
    fn recovered_is_saturating_difference() {
        assert_eq!(recovered(10, 4), 6);
        assert_eq!(recovered(4, 10), 0);
    }

    #[test]
    fn human_size_scales_units() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(2 * 1024 * 1024 * 1024), "2.0 GB");
    }

    #[test]
    fn parses_apt_simulation() {
        let simulation = "Reading package lists...\nThe following packages will be REMOVED:\n  libreoffice-core thunderbird\n0 upgraded, 0 newly installed, 2 to remove\n";
        assert_eq!(
            parse_removal_list(simulation),
            vec!["libreoffice-core", "thunderbird"]
        );
    }

    #[test]
    fn parses_nothing_when_apt_is_quiet() {
        assert!(parse_removal_list("0 upgraded, 0 newly installed, 0 to remove\n").is_empty());
    }

    #[test]
    fn parses_journal_disk_usage() {
        assert_eq!(
            parse_journal_usage("Archived and active journals take up 33.2M in the file system."),
            (33.2 * 1024.0 * 1024.0) as u64
        );
    }

    #[test]
    fn parses_human_size_units() {
        assert_eq!(parse_human_size("512"), Some(512));
        assert_eq!(parse_human_size("1K"), Some(1024));
        assert_eq!(
            parse_human_size("1.5G"),
            Some(1024 * 1024 * 1024 + 512 * 1024 * 1024)
        );
        assert_eq!(parse_human_size("junk"), None);
    }
}
