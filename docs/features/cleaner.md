# Cleaner

Frees disk space with a preview-first workflow.

- **Scan** measures every target and lists it with a checkbox and size
- Targets: APT cache, autoremovable packages, journal logs, `~/.cache` files
  older than 7 days, thumbnails, Homebrew cache
- **Clean** asks for confirmation, runs in a worker thread and streams the
  output into the log (root targets go through `pkexec julep __run ...`)
- At the end, `clean()` returns the recovered bytes (measured as
  `before - after` per target, saturating) and the app:
  - shows `Recovered X` in the status line
  - sends a desktop notification "Optimization complete"
  - re-scans the targets

CLI: `julep clean [--dry-run]` - dry-run prints the table with sizes.

Code: `src/pages/cleaner.rs`, `src/backend/cleaner.rs`.
