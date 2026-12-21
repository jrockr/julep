# Theme

The Appearance section switches the whole desktop between the installed
MacTahoe variants.

- A **dropdown** lists the variants found in `~/.themes/MacTahoe-*/cinnamon`
  (Dark, Light) - `dconf::installed_modes()`
- Sync switches choose what changes together: icons, dock, wallpaper
- Apply asks for confirmation, then writes (via the session bus):
  - `org.cinnamon.theme name`
  - `org.cinnamon.desktop.interface` gtk/icon theme
  - `org.cinnamon.desktop.wm.preferences theme`
  - `org.gnome.desktop.interface` gtk/icon theme (GTK4/Flatpak)
  - `net.launchpad.plank.dock.settings theme` (relocatable dconf path)
  - `org.cinnamon.desktop.background picture-uri`
- Plank is restarted so the dock theme applies immediately

CLI: `julep theme [dark|light] [--yes]` - toggles when no mode is given.

Code: `src/pages/theme.rs`, `src/backend/dconf.rs`.
