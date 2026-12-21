use gtk::gio;
use gtk::gio::prelude::*;
use gtk::glib;

const PLANK_DOCK_SCHEMA: &str = "net.launchpad.plank.dock.settings";
const PLANK_DOCK_PATH: &str = "/net/launchpad/plank/docks/dock1/";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Dark,
    Light,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Dark => "Dark",
            Mode::Light => "Light",
        }
    }

    pub fn theme(self) -> String {
        format!("MacTahoe-{}", self.name())
    }

    pub fn icons(self) -> String {
        format!("MacTahoe-{}", self.name().to_lowercase())
    }

    pub fn dock_theme(self) -> &'static str {
        match self {
            Mode::Dark => "MacTahoe",
            Mode::Light => "MacTahoe-Light",
        }
    }

    pub fn wallpaper(self) -> &'static str {
        match self {
            Mode::Dark => "MacTahoe-night.jpeg",
            Mode::Light => "MacTahoe-day.jpeg",
        }
    }

    pub fn other(self) -> Mode {
        match self {
            Mode::Dark => Mode::Light,
            Mode::Light => Mode::Dark,
        }
    }
}

/// What to switch alongside the theme.
#[derive(Clone, Copy)]
pub struct ApplyOptions {
    pub icons: bool,
    pub dock: bool,
    pub wallpaper: bool,
}

impl Default for ApplyOptions {
    fn default() -> Self {
        Self {
            icons: true,
            dock: true,
            wallpaper: true,
        }
    }
}

fn settings(schema: &str) -> Option<gio::Settings> {
    let source = gio::SettingsSchemaSource::default()?;
    let schema = source.lookup(schema, true)?;
    Some(gio::Settings::new_full(
        &schema,
        None::<&gio::SettingsBackend>,
        None,
    ))
}

fn plank_settings() -> Option<gio::Settings> {
    let source = gio::SettingsSchemaSource::default()?;
    let schema = source.lookup(PLANK_DOCK_SCHEMA, true)?;
    Some(gio::Settings::new_full(
        &schema,
        None::<&gio::SettingsBackend>,
        Some(PLANK_DOCK_PATH),
    ))
}

pub fn set_string(schema: &str, key: &str, value: &str) -> Result<(), String> {
    let settings = settings(schema).ok_or_else(|| format!("schema {schema} not found"))?;
    settings
        .set_string(key, value)
        .map_err(|err| format!("{schema} {key}: {err}"))
}

pub fn get_string(schema: &str, key: &str) -> Option<String> {
    settings(schema).map(|s| s.string(key).to_string())
}

pub fn set_strv(schema: &str, key: &str, values: &[&str]) -> Result<(), String> {
    let settings = settings(schema).ok_or_else(|| format!("schema {schema} not found"))?;
    settings
        .set_strv(key, values)
        .map_err(|err| format!("{schema} {key}: {err}"))
}

pub fn get_strv(schema: &str, key: &str) -> Vec<String> {
    settings(schema)
        .map(|s| s.strv(key).into_iter().map(|v| v.to_string()).collect())
        .unwrap_or_default()
}

pub fn plank_theme() -> Option<String> {
    plank_settings().map(|s| s.string("theme").to_string())
}

pub fn set_plank_theme(theme: &str) -> Result<(), String> {
    plank_settings()
        .ok_or_else(|| "plank schema not found".to_string())?
        .set_string("theme", theme)
        .map_err(|err| format!("plank theme: {err}"))
}

pub fn current_mode() -> Mode {
    let name = settings("org.cinnamon.theme")
        .map(|s| s.string("name").to_string())
        .unwrap_or_default();
    if name.contains("Light") {
        Mode::Light
    } else {
        Mode::Dark
    }
}

/// MacTahoe variants actually installed in ~/.themes (Dark first).
pub fn installed_modes() -> Vec<Mode> {
    [Mode::Dark, Mode::Light]
        .into_iter()
        .filter(|mode| {
            glib::home_dir()
                .join(format!(".themes/{}/cinnamon/cinnamon.css", mode.theme()))
                .exists()
        })
        .collect()
}

pub fn apply(mode: Mode, opts: &ApplyOptions) -> Result<(), String> {
    set_string("org.cinnamon.theme", "name", &mode.theme())?;
    set_string("org.cinnamon.desktop.interface", "gtk-theme", &mode.theme())?;
    set_string(
        "org.cinnamon.desktop.wm.preferences",
        "theme",
        &mode.theme(),
    )?;
    set_string("org.gnome.desktop.interface", "gtk-theme", &mode.theme())?;

    if opts.icons {
        set_string(
            "org.cinnamon.desktop.interface",
            "icon-theme",
            &mode.icons(),
        )?;
        set_string("org.gnome.desktop.interface", "icon-theme", &mode.icons())?;
    }

    set_plank_theme(mode.dock_theme())?;
    if opts.dock {
        restart_plank();
    }

    if opts.wallpaper
        && let Some(uri) = wallpaper_uri(mode)
    {
        set_string("org.cinnamon.desktop.background", "picture-uri", &uri)?;
    }

    Ok(())
}

fn wallpaper_uri(mode: Mode) -> Option<String> {
    let path = glib::home_dir()
        .join(".local/share/backgrounds")
        .join(mode.wallpaper());
    path.exists().then(|| format!("file://{}", path.display()))
}

fn restart_plank() {
    let _ = std::process::Command::new("pkill")
        .args(["-x", "plank"])
        .status();
    std::thread::sleep(std::time::Duration::from_millis(800));
    let _ = std::process::Command::new("plank").spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_maps_to_theme_family() {
        assert_eq!(Mode::Dark.theme(), "MacTahoe-Dark");
        assert_eq!(Mode::Light.theme(), "MacTahoe-Light");
        assert_eq!(Mode::Dark.icons(), "MacTahoe-dark");
        assert_eq!(Mode::Light.icons(), "MacTahoe-light");
        assert_eq!(Mode::Dark.dock_theme(), "MacTahoe");
        assert_eq!(Mode::Light.dock_theme(), "MacTahoe-Light");
    }

    #[test]
    fn mode_toggles_between_the_two() {
        assert_eq!(Mode::Dark.other(), Mode::Light);
        assert_eq!(Mode::Light.other(), Mode::Dark);
    }

    #[test]
    fn each_mode_has_its_own_wallpaper() {
        assert_ne!(Mode::Dark.wallpaper(), Mode::Light.wallpaper());
    }
}
