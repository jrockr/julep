use std::path::Path;
use std::process::Command;

use crate::backend::cleaner::TargetId;
use crate::backend::dconf;

pub struct Check {
    pub feature: &'static str,
    pub ok: bool,
    pub detail: String,
}

fn has_binary(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(name).is_file()))
        .unwrap_or(false)
}

pub fn plank_available() -> bool {
    has_binary("plank")
}

pub fn ulauncher_available() -> bool {
    Path::new("/usr/bin/ulauncher").exists()
}

pub fn fwupd_available() -> bool {
    Path::new("/usr/bin/fwupdmgr").exists()
}

pub fn brew_available() -> bool {
    has_binary("brew") || Path::new("/home/linuxbrew/.linuxbrew/bin/brew").exists()
}

pub fn pkexec_available() -> bool {
    has_binary("pkexec")
}

pub fn mactahoe_available() -> bool {
    !dconf::installed_modes().is_empty()
}

pub fn mactahoe_icons_available() -> bool {
    let icons = gtk::glib::home_dir().join(".local/share/icons");
    icons.join("MacTahoe-dark").exists() || icons.join("MacTahoe-light").exists()
}

pub fn session_bus() -> bool {
    std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some()
}

/// A cleaner target is available when its tooling exists.
pub fn target_available(id: TargetId) -> bool {
    match id {
        TargetId::BrewCache => brew_available(),
        _ => true,
    }
}

pub fn parse_cinnamon_version(text: &str) -> Option<(u32, u32)> {
    let version = text.split_whitespace().find(|part| {
        part.chars()
            .next()
            .map(|c| c.is_ascii_digit())
            .unwrap_or(false)
    })?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor))
}

/// The appmenu CSS and panel tweaks need Cinnamon 6 or newer.
pub fn cinnamon_version_ok(text: &str) -> bool {
    parse_cinnamon_version(text)
        .map(|(major, _)| major >= 6)
        .unwrap_or(false)
}

fn cinnamon_version() -> String {
    Command::new("cinnamon")
        .arg("--version")
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_default()
}

pub fn checks() -> Vec<Check> {
    let version = cinnamon_version();
    vec![
        Check {
            feature: "Cinnamon",
            ok: cinnamon_version_ok(&version),
            detail: if version.is_empty() {
                "version unknown".into()
            } else {
                format!("{version} - needs 6 or newer for the appmenu tweaks")
            },
        },
        Check {
            feature: "MacTahoe theme",
            ok: mactahoe_available(),
            detail: if mactahoe_available() {
                "theme variants installed".into()
            } else {
                "not installed - theme switching disabled".into()
            },
        },
        Check {
            feature: "Plank dock",
            ok: plank_available(),
            detail: if plank_available() {
                "installed".into()
            } else {
                "not installed - dock sync disabled".into()
            },
        },
        Check {
            feature: "Ulauncher",
            ok: ulauncher_available(),
            detail: if ulauncher_available() {
                "installed".into()
            } else {
                "not installed - launcher setup skipped".into()
            },
        },
        Check {
            feature: "Firmware updates (fwupd)",
            ok: fwupd_available(),
            detail: if fwupd_available() {
                "fwupdmgr available".into()
            } else {
                "fwupdmgr not found - check disabled".into()
            },
        },
        Check {
            feature: "Homebrew",
            ok: brew_available(),
            detail: if brew_available() {
                "installed".into()
            } else {
                "not installed - brew cleanup disabled".into()
            },
        },
        Check {
            feature: "pkexec",
            ok: pkexec_available(),
            detail: if pkexec_available() {
                "available".into()
            } else {
                "not available - root actions disabled".into()
            },
        },
        Check {
            feature: "Session bus",
            ok: session_bus(),
            detail: if session_bus() {
                "connected".into()
            } else {
                "not found - dconf changes may not apply to running apps".into()
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cinnamon_versions() {
        assert_eq!(parse_cinnamon_version("Cinnamon 6.8.7"), Some((6, 8)));
        assert_eq!(parse_cinnamon_version("Cinnamon 4.6.0"), Some((4, 6)));
        assert_eq!(parse_cinnamon_version("no version here"), None);
    }

    #[test]
    fn requires_cinnamon_six() {
        assert!(cinnamon_version_ok("Cinnamon 6.8.7"));
        assert!(!cinnamon_version_ok("Cinnamon 4.6.0"));
        assert!(!cinnamon_version_ok(""));
    }
}
