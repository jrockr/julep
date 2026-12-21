use std::fs;
use std::path::PathBuf;
use std::process::Command;

use gtk::glib;

use crate::backend::dconf::{self, ApplyOptions, Mode};

#[derive(Clone, Copy, PartialEq)]
pub enum Status {
    Applied,
    Missing,
    NotInstalled,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Applied => "applied",
            Status::Missing => "missing",
            Status::NotInstalled => "not installed",
        }
    }
}

pub struct Component {
    pub name: &'static str,
    pub description: String,
    pub status: Status,
}

const CSS_MARKER: &str = "/* ==== julep tweaks ==== */";
const TWEAKS_DARK: &str = include_str!("../../assets/css/tweaks-dark.css");
const TWEAKS_LIGHT: &str = include_str!("../../assets/css/tweaks-light.css");
const APPLE_SVG: &str = include_str!("../../assets/icons/apple-logo.svg");

const APPLE_ICON_PATH: &str = ".local/share/icons/hicolor/scalable/apps/apple-logo.svg";
const MENU_JSON_PATH: &str = ".config/cinnamon/spices/menu@cinnamon.org/0.json";

fn home() -> PathBuf {
    glib::home_dir()
}

fn is_mac(value: Option<String>) -> bool {
    value.map(|v| v.starts_with("MacTahoe")).unwrap_or(false)
}

fn theme_css_has_marker(mode: Mode) -> bool {
    fs::read_to_string(home().join(format!(".themes/{}/cinnamon/cinnamon.css", mode.theme())))
        .map(|css| css.contains(CSS_MARKER))
        .unwrap_or(false)
}

fn menu_apple_set() -> bool {
    home().join(APPLE_ICON_PATH).exists()
        && fs::read_to_string(home().join(MENU_JSON_PATH))
            .map(|j| j.contains("\"value\": \"apple-logo\""))
            .unwrap_or(false)
}

fn ulauncher_installed() -> bool {
    PathBuf::from("/usr/bin/ulauncher").exists()
}

fn ulauncher_autostart() -> bool {
    home().join(".config/autostart/ulauncher.desktop").exists()
}

fn ulauncher_running() -> bool {
    Command::new("pgrep")
        .args(["-f", "ulauncher --hide-window"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn plank_running() -> bool {
    Command::new("pgrep")
        .args(["-x", "plank"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn status(ok: bool, missing: bool) -> Status {
    if ok {
        Status::Applied
    } else if missing {
        Status::NotInstalled
    } else {
        Status::Missing
    }
}

fn push(log: &mut Vec<String>, ok: bool, ok_msg: String, err: String) {
    log.push(if ok { ok_msg } else { err });
}

pub fn check_all() -> Vec<Component> {
    let mode = dconf::current_mode();
    let theme_ok = is_mac(dconf::get_string("org.cinnamon.theme", "name"))
        && is_mac(dconf::get_string(
            "org.cinnamon.desktop.interface",
            "gtk-theme",
        ))
        && is_mac(dconf::get_string(
            "org.cinnamon.desktop.wm.preferences",
            "theme",
        ));
    let icons_ok = is_mac(dconf::get_string(
        "org.cinnamon.desktop.interface",
        "icon-theme",
    )) && dconf::get_string("org.cinnamon.desktop.interface", "cursor-theme")
        .as_deref()
        == Some("WhiteSur-cursors");
    let buttons_ok = dconf::get_string("org.cinnamon.desktop.wm.preferences", "button-layout")
        .as_deref()
        == Some("close,minimize,maximize:");
    let panel = dconf::get_strv("org.cinnamon", "panels-enabled");
    let height = dconf::get_strv("org.cinnamon", "panels-height");
    let panel_ok =
        panel.iter().any(|p| p.ends_with(":top")) && height.iter().any(|h| h.ends_with(":28"));

    vec![
        Component {
            name: "Desktop theme",
            description: format!(
                "GTK, Cinnamon and window borders · MacTahoe-{}",
                mode.name()
            ),
            status: status(theme_ok, false),
        },
        Component {
            name: "Icons & cursors",
            description: "MacTahoe icons · WhiteSur cursors".into(),
            status: status(icons_ok, false),
        },
        Component {
            name: "Window buttons",
            description: "Traffic lights on the left".into(),
            status: status(buttons_ok, false),
        },
        Component {
            name: "Panel",
            description: "Top edge · 28px".into(),
            status: status(panel_ok, false),
        },
        Component {
            name: "Panel glass & menu CSS",
            description: format!("Contrast and glass tweaks for {}", mode.theme()),
            status: status(theme_css_has_marker(mode), false),
        },
        Component {
            name: "Menu apple icon",
            description: "Apple logo as the menu button".into(),
            status: status(menu_apple_set(), false),
        },
        Component {
            name: "Plank dock",
            description: "MacTahoe dock theme · running".into(),
            status: status(
                dconf::plank_theme()
                    .map(|t| t.starts_with("MacTahoe"))
                    .unwrap_or(false)
                    && plank_running(),
                false,
            ),
        },
        Component {
            name: "Ulauncher",
            description: "Spotlight launcher · Ctrl+Space · autostart".into(),
            status: status(
                ulauncher_installed() && ulauncher_autostart() && ulauncher_running(),
                !ulauncher_installed(),
            ),
        },
    ]
}

/// Re-apply everything. Returns log lines.
pub fn apply_all() -> Vec<String> {
    let mode = dconf::current_mode();
    let mut log = Vec::new();

    match dconf::apply(mode, &ApplyOptions::default()) {
        Ok(()) => push(
            &mut log,
            true,
            format!("theme: {} applied", mode.theme()),
            String::new(),
        ),
        Err(err) => push(
            &mut log,
            false,
            String::new(),
            format!("theme: FAILED {err}"),
        ),
    }

    match dconf::set_string(
        "org.cinnamon.desktop.wm.preferences",
        "button-layout",
        "close,minimize,maximize:",
    ) {
        Ok(()) => push(
            &mut log,
            true,
            "buttons: traffic lights on the left".into(),
            String::new(),
        ),
        Err(err) => push(
            &mut log,
            false,
            String::new(),
            format!("buttons: FAILED {err}"),
        ),
    }

    match dconf::set_strv("org.cinnamon", "panels-enabled", &["1:0:top"])
        .and_then(|()| dconf::set_strv("org.cinnamon", "panels-height", &["1:28"]))
    {
        Ok(()) => push(&mut log, true, "panel: top · 28px".into(), String::new()),
        Err(err) => push(
            &mut log,
            false,
            String::new(),
            format!("panel: FAILED {err}"),
        ),
    }

    // CSS tweaks
    let css_path = home().join(format!(".themes/{}/cinnamon/cinnamon.css", mode.theme()));
    match fs::read_to_string(&css_path) {
        Ok(content) if content.contains(CSS_MARKER) => push(
            &mut log,
            true,
            "css: tweaks already present".into(),
            String::new(),
        ),
        Ok(content) => {
            let block = match mode {
                Mode::Dark => TWEAKS_DARK,
                Mode::Light => TWEAKS_LIGHT,
            };
            match fs::write(&css_path, format!("{content}\n{block}")) {
                Ok(()) => push(&mut log, true, "css: tweaks appended".into(), String::new()),
                Err(err) => push(&mut log, false, String::new(), format!("css: FAILED {err}")),
            }
        }
        Err(err) => push(&mut log, false, String::new(), format!("css: FAILED {err}")),
    }

    // Menu apple icon
    let icon_path = home().join(APPLE_ICON_PATH);
    if let Some(dir) = icon_path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    match fs::write(&icon_path, APPLE_SVG) {
        Ok(()) => push(
            &mut log,
            true,
            "menu icon: apple logo installed".into(),
            String::new(),
        ),
        Err(err) => push(
            &mut log,
            false,
            String::new(),
            format!("menu icon: FAILED {err}"),
        ),
    }
    let json_path = home().join(MENU_JSON_PATH);
    match fs::read_to_string(&json_path) {
        Ok(content) => match patch_menu_icon(&content, "apple-logo") {
            Some(patched) => match fs::write(&json_path, patched) {
                Ok(()) => push(
                    &mut log,
                    true,
                    "menu icon: set to apple-logo (restart Cinnamon to see it)".into(),
                    String::new(),
                ),
                Err(err) => push(
                    &mut log,
                    false,
                    String::new(),
                    format!("menu icon: FAILED {err}"),
                ),
            },
            None => push(
                &mut log,
                true,
                "menu icon: already apple-logo".into(),
                String::new(),
            ),
        },
        Err(err) => push(
            &mut log,
            false,
            String::new(),
            format!("menu icon: FAILED {err}"),
        ),
    }

    // Ulauncher
    if ulauncher_installed() {
        if !ulauncher_autostart() {
            let autostart = home().join(".config/autostart/ulauncher.desktop");
            if let Some(dir) = autostart.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let entry = "[Desktop Entry]\nType=Application\nName=Ulauncher\nComment=Application launcher\nExec=ulauncher --hide-window\nTerminal=false\nX-GNOME-Autostart-enabled=true\n";
            match fs::write(&autostart, entry) {
                Ok(()) => push(
                    &mut log,
                    true,
                    "ulauncher: autostart entry written".into(),
                    String::new(),
                ),
                Err(err) => push(
                    &mut log,
                    false,
                    String::new(),
                    format!("ulauncher: FAILED {err}"),
                ),
            }
        } else {
            push(
                &mut log,
                true,
                "ulauncher: autostart present".into(),
                String::new(),
            );
        }
        if !ulauncher_running() && std::env::var("DISPLAY").is_ok() {
            let _ = Command::new("ulauncher").arg("--hide-window").spawn();
            push(&mut log, true, "ulauncher: started".into(), String::new());
        }
    } else {
        log.push("ulauncher: not installed - `sudo apt install ulauncher`".into());
    }

    log
}

/// Point the menu applet's icon setting at `icon`. Returns None if unchanged.
fn patch_menu_icon(content: &str, icon: &str) -> Option<String> {
    let key = content.find("\"menu-icon\": {")?;
    let value_start = content[key..].find("\"value\": \"")? + key + "\"value\": \"".len();
    let value_end = content[value_start..].find('"')? + value_start;
    if &content[value_start..value_end] == icon {
        return None;
    }
    Some(format!(
        "{}{icon}{}",
        &content[..value_start],
        &content[value_end..]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
    "menu-icon": {
        "type": "iconfilechooser",
        "value": "linuxmint-logo-ring-symbolic"
    },
    "menu-label": {
        "value": "keep me"
    }
}"#;

    #[test]
    fn patches_only_the_menu_icon_value() {
        let patched = patch_menu_icon(SAMPLE, "apple-logo").expect("should patch");
        assert!(patched.contains("\"value\": \"apple-logo\""));
        assert!(patched.contains("\"value\": \"keep me\""));
        assert!(!patched.contains("linuxmint-logo-ring-symbolic"));
    }

    #[test]
    fn no_change_when_already_set() {
        let already = SAMPLE.replace("linuxmint-logo-ring-symbolic", "apple-logo");
        assert!(patch_menu_icon(&already, "apple-logo").is_none());
    }

    #[test]
    fn no_change_when_key_missing() {
        assert!(patch_menu_icon("{}", "apple-logo").is_none());
    }
}
