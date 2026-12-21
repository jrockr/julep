# Setup

Checks every part of the MacTahoe look and re-applies it on demand.

- Eight components: desktop theme, icons & cursors, window buttons, panel,
  panel glass & menu CSS, Apple menu icon, Plank dock, Ulauncher
- **Check** re-reads the live state and updates each badge in place
  (`applied` / `missing` / `not installed`) plus an `N/8 applied` summary -
  no rows are destroyed or recreated
- **Refresh** asks for confirmation, runs the full re-apply and logs each
  action

Re-apply includes:
- theme/icon/panel/button settings via dconf (`backend::dconf`)
- the CSS tweaks appended idempotently to
  `~/.themes/MacTahoe-*/cinnamon/cinnamon.css` (marker:
  `/* ==== julep tweaks ==== */`, sources in `assets/css/`)
- the Apple menu icon (`assets/icons/apple-logo.svg` → hicolor + applet JSON)
- Ulauncher autostart

CLI: `julep setup --check` shows the status; `julep setup [--yes]` re-applies.

Code: `src/pages/setup.rs`, `src/backend/setup.rs`.
