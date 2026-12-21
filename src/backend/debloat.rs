use std::process::Command;

use crate::backend::cleaner::parse_removal_list;
use crate::backend::pkexec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PresetId {
    Office,
    Media,
    Bare,
}

impl PresetId {
    pub fn label(self) -> &'static str {
        match self {
            PresetId::Office => "office",
            PresetId::Media => "media",
            PresetId::Bare => "bare",
        }
    }

    pub fn from_label(label: &str) -> Option<PresetId> {
        match label {
            "office" => Some(PresetId::Office),
            "media" => Some(PresetId::Media),
            "bare" => Some(PresetId::Bare),
            _ => None,
        }
    }
}

pub struct Preset {
    pub id: PresetId,
    pub name: &'static str,
    pub description: &'static str,
    pub patterns: &'static [&'static str],
}

pub const PRESETS: &[Preset] = &[
    Preset {
        id: PresetId::Office,
        name: "Office & docs",
        description: "LibreOffice suite, Thunderbird, Simple Scan, Drawing, Thingy",
        patterns: &[
            "libreoffice*",
            "thunderbird",
            "simple-scan",
            "drawing",
            "thingy",
        ],
    },
    Preset {
        id: PresetId::Media,
        name: "Media & chat",
        description: "Hexchat, Transmission, Rhythmbox, Hypnotix, Celluloid, Sticky, Warpinator, Web App Manager",
        patterns: &[
            "hexchat",
            "transmission-gtk",
            "rhythmbox",
            "hypnotix",
            "celluloid",
            "sticky",
            "warpinator",
            "webapp-manager",
        ],
    },
    Preset {
        id: PresetId::Bare,
        name: "Bare minimum",
        description: "Everything above plus optional games - aggressive",
        patterns: &[
            "libreoffice*",
            "thunderbird",
            "simple-scan",
            "drawing",
            "thingy",
            "hexchat",
            "transmission-gtk",
            "rhythmbox",
            "hypnotix",
            "celluloid",
            "sticky",
            "warpinator",
            "webapp-manager",
            "aisleriot",
            "gnome-mahjongg",
            "gnome-mines",
            "gnome-sudoku",
            "sgt-launcher",
        ],
    },
];

/// Packages that keep the desktop usable - never removed.
pub const PROTECTED: &[&str] = &[
    "cinnamon",
    "nemo",
    "xed",
    "lightdm",
    "mintupdate",
    "mintinstall",
    "mintdrivers",
    "timeshift",
    "network-manager",
    "linux-firmware",
    "flatpak",
    "firefox",
    "plymouth",
    "velocitty",
    "grub",
    "linux-image",
];

pub fn is_protected(package: &str) -> bool {
    PROTECTED
        .iter()
        .any(|protected| package == *protected || package.starts_with(protected))
}

pub fn patterns(id: PresetId) -> &'static [&'static str] {
    PRESETS
        .iter()
        .find(|preset| preset.id == id)
        .map(|preset| preset.patterns)
        .unwrap_or(&[])
}

fn matches(pattern: &str, package: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => package.starts_with(prefix),
        None => package == pattern,
    }
}

/// Installed packages matching the preset's patterns (globs expanded), sorted.
pub fn expand(id: PresetId, installed: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for pattern in patterns(id) {
        for package in installed {
            if matches(pattern, package) && !out.contains(package) {
                out.push(package.clone());
            }
        }
    }
    out.sort();
    out
}

fn installed_packages() -> Vec<String> {
    let Ok(output) = Command::new("dpkg-query")
        .args(["-W", "-f=${binary:Package}\n"])
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

fn package_sizes(packages: &[String]) -> Vec<u64> {
    if packages.is_empty() {
        return Vec::new();
    }
    let Ok(output) = Command::new("dpkg-query")
        .args(["-W", "-f=${binary:Package} ${Installed-Size}\n"])
        .args(packages)
        .output()
    else {
        return vec![0; packages.len()];
    };
    let mut sizes: Vec<(String, u64)> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let (name, kb) = line.rsplit_once(' ')?;
            Some((name.to_string(), kb.trim().parse::<u64>().ok()? * 1024))
        })
        .collect();
    packages
        .iter()
        .map(|package| {
            let index = sizes.iter().position(|(name, _)| name == package);
            index.map(|i| sizes.remove(i).1).unwrap_or(0)
        })
        .collect()
}

fn simulation_removals(packages: &[String]) -> Vec<String> {
    if packages.is_empty() {
        return Vec::new();
    }
    let Ok(output) = Command::new("apt-get")
        .args(["-s", "purge"])
        .args(packages)
        .output()
    else {
        return Vec::new();
    };
    parse_removal_list(&String::from_utf8_lossy(&output.stdout))
}

pub struct PresetScan {
    pub id: PresetId,
    pub name: &'static str,
    pub description: &'static str,
    /// Installed packages and their size in bytes.
    pub packages: Vec<(String, u64)>,
    /// Protected packages the purge would also remove - removal is refused.
    pub conflicts: Vec<String>,
}

impl PresetScan {
    pub fn total_size(&self) -> u64 {
        self.packages.iter().map(|(_, size)| size).sum()
    }
}

pub fn scan_all() -> Vec<PresetScan> {
    let installed = installed_packages();
    PRESETS
        .iter()
        .map(|preset| {
            let packages = expand(preset.id, &installed);
            let sizes = package_sizes(&packages);
            let conflicts: Vec<String> = simulation_removals(&packages)
                .into_iter()
                .filter(|package| is_protected(package))
                .collect();
            PresetScan {
                id: preset.id,
                name: preset.name,
                description: preset.description,
                packages: packages.into_iter().zip(sizes).collect(),
                conflicts,
            }
        })
        .collect()
}

/// Purge the packages through pkexec. `log` receives progress lines.
pub fn remove(packages: &[String], log: &mut dyn FnMut(String)) {
    if packages.is_empty() {
        return;
    }
    let mut argv: Vec<&str> = vec!["apt-get", "purge", "-y"];
    argv.extend(packages.iter().map(String::as_str));
    log(format!("$ sudo {}", argv.join(" ")));
    match pkexec::run(&argv) {
        Ok(text) => {
            for line in text.lines().take(8) {
                log(line.to_string());
            }
        }
        Err(err) => log(format!("FAILED: {err}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed() -> Vec<String> {
        [
            "libreoffice-writer",
            "libreoffice-calc",
            "thunderbird",
            "hexchat",
            "rhythmbox",
            "firefox",
            "cinnamon",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    #[test]
    fn glob_patterns_expand_against_installed() {
        let packages = expand(PresetId::Office, &installed());
        assert_eq!(
            packages,
            vec!["libreoffice-calc", "libreoffice-writer", "thunderbird"]
        );
    }

    #[test]
    fn bare_includes_office_and_media() {
        let bare = patterns(PresetId::Bare);
        for id in [PresetId::Office, PresetId::Media] {
            for pattern in patterns(id) {
                assert!(bare.contains(pattern), "bare is missing {pattern}");
            }
        }
    }

    #[test]
    fn exact_names_only_match_exactly() {
        assert!(matches("hexchat", "hexchat"));
        assert!(!matches("hexchat", "hexchat-common"));
    }

    #[test]
    fn core_packages_are_protected() {
        assert!(is_protected("cinnamon"));
        assert!(is_protected("cinnamon-common"));
        assert!(is_protected("linux-image-7.0.0-48-generic"));
        assert!(!is_protected("thunderbird"));
    }

    #[test]
    fn preset_labels_round_trip() {
        for id in [PresetId::Office, PresetId::Media, PresetId::Bare] {
            assert_eq!(PresetId::from_label(id.label()), Some(id));
        }
        assert_eq!(PresetId::from_label("nope"), None);
    }
}
