use std::fs;
use std::process::Command;

use crate::backend::cleaner::human_size;

pub struct InfoEntry {
    pub label: &'static str,
    pub value: String,
}

pub fn collect() -> Vec<InfoEntry> {
    let mut entries = Vec::new();

    entries.push(InfoEntry {
        label: "OS",
        value: fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|text| os_pretty_name(&text))
            .unwrap_or_else(|| "Linux".into()),
    });

    entries.push(InfoEntry {
        label: "Kernel",
        value: fs::read_to_string("/proc/sys/kernel/osrelease")
            .map(|v| v.trim().to_string())
            .unwrap_or_default(),
    });

    entries.push(InfoEntry {
        label: "CPU",
        value: fs::read_to_string("/proc/cpuinfo")
            .ok()
            .and_then(|text| cpu_model(&text))
            .unwrap_or_default(),
    });

    let gpus = Command::new("lspci")
        .output()
        .map(|out| gpu_names(&String::from_utf8_lossy(&out.stdout)))
        .unwrap_or_default();
    entries.push(InfoEntry {
        label: "GPU",
        value: if gpus.is_empty() {
            "unknown".into()
        } else {
            gpus.join(" · ")
        },
    });

    if let Some((total, available)) = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|text| meminfo_total_available(&text))
    {
        entries.push(InfoEntry {
            label: "Memory",
            value: format!(
                "{} used of {}",
                human_size((total - available) * 1024),
                human_size(total * 1024)
            ),
        });
    }

    if let Some(disk) = disk_space() {
        entries.push(InfoEntry {
            label: "Disk",
            value: disk,
        });
    }

    if let Some(battery) = battery() {
        entries.push(InfoEntry {
            label: "Battery",
            value: battery,
        });
    }

    let uptime = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|text| text.split_whitespace().next()?.parse::<f64>().ok())
        .map(|seconds| format_uptime(seconds as u64))
        .unwrap_or_default();
    entries.push(InfoEntry {
        label: "Uptime",
        value: uptime,
    });

    entries
}

pub fn os_pretty_name(text: &str) -> Option<String> {
    text.lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .map(|value| value.trim_matches('"').to_string())
}

pub fn cpu_model(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        line.strip_prefix("model name").map(|rest| {
            rest.trim_start_matches(|c: char| c == ':' || c.is_whitespace())
                .to_string()
        })
    })
}

pub fn meminfo_total_available(text: &str) -> Option<(u64, u64)> {
    let mut total = None;
    let mut available = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = rest.split_whitespace().next().and_then(|v| v.parse().ok());
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            available = rest.split_whitespace().next().and_then(|v| v.parse().ok());
        }
    }
    total.zip(available)
}

pub fn gpu_names(lspci: &str) -> Vec<String> {
    lspci
        .lines()
        .filter(|line| line.contains("VGA") || line.contains("3D controller"))
        .filter_map(|line| line.split(": ").nth(1))
        .map(str::to_string)
        .collect()
}

pub fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = seconds % 86400 / 3600;
    let minutes = seconds % 3600 / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

fn disk_space() -> Option<String> {
    let output = Command::new("df")
        .args(["-B1", "--output=size,avail", "/"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut parts = text.lines().nth(1)?.split_whitespace();
    let size: u64 = parts.next()?.parse().ok()?;
    let available: u64 = parts.next()?.parse().ok()?;
    Some(format!(
        "{} free of {}",
        human_size(available),
        human_size(size)
    ))
}

fn battery() -> Option<String> {
    let capacity = fs::read_to_string("/sys/class/power_supply/BAT0/capacity").ok()?;
    let status = fs::read_to_string("/sys/class/power_supply/BAT0/status").unwrap_or_default();
    Some(format!(
        "{}% ({})",
        capacity.trim(),
        status.trim().to_lowercase()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_os_release() {
        let text = "NAME=\"Linux Mint\"\nPRETTY_NAME=\"Linux Mint 27 (Adrien)\"\nID=linuxmint\n";
        assert_eq!(
            os_pretty_name(text).as_deref(),
            Some("Linux Mint 27 (Adrien)")
        );
    }

    #[test]
    fn parses_cpu_model() {
        let text = "processor\t: 0\nmodel name\t: AMD Ryzen 7 5800H with Radeon Graphics\n";
        assert_eq!(
            cpu_model(text).as_deref(),
            Some("AMD Ryzen 7 5800H with Radeon Graphics")
        );
    }

    #[test]
    fn parses_meminfo() {
        let text = "MemTotal:       16000000 kB\nMemFree:         1000000 kB\nMemAvailable:   12000000 kB\n";
        assert_eq!(
            meminfo_total_available(text),
            Some((16_000_000, 12_000_000))
        );
    }

    #[test]
    fn collects_gpu_lines_only() {
        let lspci = "\
01:00.0 VGA compatible controller: NVIDIA Corporation GA107M [GeForce RTX 3050 Ti Mobile] (rev a1)
03:00.0 Network controller: Intel Corporation Wi-Fi 6 AX200
05:00.0 VGA compatible controller: Advanced Micro Devices, Inc. [AMD/ATI] Cezanne (rev c5)
";
        let gpus = gpu_names(lspci);
        assert_eq!(gpus.len(), 2);
        assert!(gpus[0].contains("RTX 3050 Ti"));
        assert!(gpus[1].contains("Cezanne"));
    }

    #[test]
    fn formats_uptime() {
        assert_eq!(format_uptime(90), "1m");
        assert_eq!(format_uptime(3 * 3600 + 5 * 60), "3h 5m");
        assert_eq!(format_uptime(86400 + 2 * 3600 + 59), "1d 2h 0m");
    }
}
