use std::fs;
use std::path::Path;
use std::process::Command;

use crate::backend::pkexec;

#[derive(Clone, Copy, PartialEq)]
pub enum State {
    Ok,
    Info,
    Warn,
    Missing,
}

pub struct DriverRow {
    pub name: &'static str,
    pub detail: String,
    pub state: State,
}

pub fn collect() -> Vec<DriverRow> {
    let mut rows = Vec::new();

    // NVIDIA
    let nvidia = fs::read_to_string("/proc/driver/nvidia/version").ok();
    let nvidia_hw = lspci_has("NVIDIA");
    let (state, detail) = match (&nvidia, nvidia_hw) {
        (Some(text), _) => (
            State::Ok,
            format!("driver {}", nvidia_version(text).unwrap_or_default()),
        ),
        (None, true) => (State::Warn, "hardware present, driver not loaded".into()),
        (None, false) => (State::Info, "no NVIDIA hardware".into()),
    };
    rows.push(DriverRow {
        name: "NVIDIA GPU",
        detail,
        state,
    });

    // AMD P-State
    let pstate = fs::read_to_string("/sys/devices/system/cpu/amd_pstate/status")
        .map(|v| v.trim().to_string())
        .ok();
    rows.push(DriverRow {
        name: "AMD P-State",
        detail: pstate.clone().unwrap_or_else(|| "not exposed".into()),
        state: if pstate.as_deref() == Some("active") {
            State::Ok
        } else {
            State::Warn
        },
    });

    // asus-wmi
    let asus = Path::new("/sys/module/asus_wmi").exists();
    rows.push(DriverRow {
        name: "ASUS WMI",
        detail: if asus {
            "loaded · hotkeys available".into()
        } else {
            "not loaded".into()
        },
        state: if asus { State::Ok } else { State::Warn },
    });

    // Keyboard backlight
    let led = Path::new("/sys/class/leds/asus::kbd_backlight").exists();
    let level = fs::read_to_string("/sys/class/leds/asus::kbd_backlight/brightness")
        .map(|v| v.trim().to_string())
        .unwrap_or_default();
    rows.push(DriverRow {
        name: "Keyboard backlight",
        detail: if led {
            format!("asus::kbd_backlight · level {level}")
        } else {
            "not exposed".into()
        },
        state: if led { State::Ok } else { State::Warn },
    });

    // fwupd
    let fwupd = Path::new("/usr/bin/fwupdmgr").exists();
    rows.push(DriverRow {
        name: "Firmware updates",
        detail: if fwupd {
            "fwupd · use Check for updates".into()
        } else {
            "fwupd not installed".into()
        },
        state: if fwupd { State::Info } else { State::Missing },
    });

    // AULA keyboard
    let aula = fs::read_dir("/dev/input/by-id")
        .map(|entries| {
            entries
                .flatten()
                .any(|entry| entry.file_name().to_string_lossy().contains("AULA"))
        })
        .unwrap_or(false);
    rows.push(DriverRow {
        name: "AULA F108Pro",
        detail: if aula {
            "connected".into()
        } else {
            "not connected".into()
        },
        state: if aula { State::Ok } else { State::Info },
    });

    rows
}

fn lspci_has(vendor: &str) -> bool {
    Command::new("lspci")
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).contains(vendor))
        .unwrap_or(false)
}

pub fn nvidia_version(text: &str) -> Option<String> {
    text.lines()
        .find(|line| line.contains("Kernel Module"))
        .and_then(|line| {
            line.split_whitespace()
                .find(|token| {
                    token.starts_with(|c: char| c.is_ascii_digit()) && token.contains('.')
                })
                .map(str::to_string)
        })
}

pub fn fwupd_check(log: &mut dyn FnMut(String)) {
    log("$ sudo fwupdmgr get-updates".into());
    match pkexec::run(&["fwupdmgr", "get-updates"]) {
        Ok(text) => {
            for line in text.lines().take(10) {
                log(line.to_string());
            }
        }
        Err(err) => log(format!("FAILED: {err}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nvidia_version() {
        let text = "NVRM version: NVIDIA UNIX x86_64 Kernel Module  595.44.01  Wed Nov 11 12:00:00 UTC 2026\nGCC version: gcc 15\n";
        assert_eq!(nvidia_version(text).as_deref(), Some("595.44.01"));
    }

    #[test]
    fn parses_open_module_nvidia_version() {
        let text = "NVRM version: NVIDIA UNIX Open Kernel Module for x86_64  595.44.01  Wed Nov 11 12:00:00 UTC 2026\n";
        assert_eq!(nvidia_version(text).as_deref(), Some("595.44.01"));
    }

    #[test]
    fn no_nvidia_version_without_module_line() {
        assert_eq!(nvidia_version("GCC version: gcc 15\n"), None);
    }
}
