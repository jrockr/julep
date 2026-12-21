# Confirmations

Every action that executes something asks first.

- GUI: `pages::confirm(heading, body, action)` shows an `AdwAlertDialog`
  with Cancel / Continue before:
  - Theme: Apply
  - Setup: Refresh
  - Cleaner: Clean
  - Debloat: Remove selected
  - Drivers: Check firmware updates
- CLI: `theme` and `setup` prompt `[y/N]` unless `--yes` is passed;
  `clean` and `debloat` already prompt; privileged commands additionally hit
  polkit's own authentication prompt
- Destructive dialogs use the destructive response style, confirmations the
  suggested style

Code: `src/pages/mod.rs` (`confirm`), `src/main.rs` (`ask`).
