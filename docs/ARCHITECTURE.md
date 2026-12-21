# Architecture

## Stack

- **Rust** (edition 2024)
- **gtk4-rs + libadwaita** for the GUI (`libadwaita` crate)
- **GLib main loop** - no async runtime; blocking work runs on threads and
  reports back through a `glib::MainContext` channel
- **clap** (derive) for the CLI
- **gio::Settings** for every dconf access (never shell out to gsettings)

## Layout

```
src/
├── main.rs          clap dispatch: no subcommand → GUI, else CLI
├── gui/
│   ├── application.rs  AdwApplication, app id, actions
│   └── window.rs       AdwApplicationWindow, sidebar + stack
├── pages/           one module per page (theme, setup, cleaner, debloat, info, drivers)
├── backend/
│   ├── dconf.rs     gio::Settings helpers, key paths, theme mapping
│   ├── apt.rs       installed packages, purge/clean commands (queries + argv)
│   ├── pkexec.rs    privileged runner: argv, streamed output, exit code
│   └── system.rs    /proc, /sys, lspci, fwupd readers
└── utils/           logging, size formatting
```

## Testing

- Every backend parser and pure function gets unit tests (`#[cfg(test)]`
  in the same module) - `cargo test` must pass before a phase is merged
- GTK-dependent code stays thin so the logic is testable without a display

## Rules

- **One direction of data**: pages call backend functions, never shell out
  directly.
- **dconf writes go through the session bus** (gio::Settings). Lesson from the
  system setup: direct file writes desync from the running dconf service.
- **Privileged commands are argv arrays**, executed via `pkexec`, never
  `sh -c` strings.
- **Every destructive action is previewable** and returns a log of what it did.
- Blocking calls (apt, fwupd, scans) run in a thread; the UI stays responsive.
