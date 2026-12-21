# Changelog

All notable changes to this project are documented here, following
[Keep a Changelog](https://keepachangelog.com/) and
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Security assurance in CI: cargo-audit (RustSec), cargo-deny policy (advisories, licenses, sources), Snyk (token-gated), Dependabot, and a README security section

## [1.0.2] - 2026-12-21

### Changed

- License set to MIT (LICENSE file, Cargo.toml, README, About dialog)

## [1.0.1] - 2026-12-21

### Added

- CI workflow: format check, clippy (deny warnings), tests and `.deb` build

### Changed

- The user-cache cleaner skips cache directories of running applications

### Fixed

- Clippy: collapsible `if` in the directory size walker

## [1.0.0] - 2026-12-21

First stable release - all v1 acceptance criteria met (see 0.1.0 … 0.5.0 for the full history).

### Added

- Complete GTK4 GUI with six tool pages and a CLI mirroring every feature
- MacTahoe theme management, setup re-apply, cleaner, debloat, system info, drivers
- Compatibility checks, confirmations before every action, desktop notifications
- `.deb` packaging with polkit action, desktop entry and app icon


## [0.5.0] - 2026-12-21

### Added

- About dialog (name, version, icon, description) from the headerbar menu
- Select all / Select none buttons on the Debloat page

## [0.4.0] - 2026-12-21

### Added

- Compatibility checks: unsupported environment features are reported in the Setup page and their controls are greyed out (theme apply, dock/icon sync, brew cleanup, debloat presets with protected-package conflicts, firmware check)

## [0.3.1] - 2026-12-21

### Added

- Requirements register with stable requirement IDs (`docs/REQUIREMENTS.md`)
- Dark-mode panel glass in the MacTahoe tweaks

## [0.3.0] - 2026-12-21

### Added

- Theme dropdown listing the installed MacTahoe variants
- Desktop notification with recovered disk space when an optimization completes
- Confirmation before every action: GUI dialogs for Apply/Refresh/Clean/Remove/Check, `--yes` prompts in the CLI
- `julep setup --check` status output
- Per-feature documentation in `docs/features/`

### Fixed

- Setup Check updates every component badge in place; Refresh re-applies and then re-checks

## [0.2.0] - 2026-12-21

### Added

- Packaging: `.deb` build script (`packaging/build-deb.sh`), desktop entry, hicolor app icon and polkit policy
- Hidden `julep __run` helper so pkexec prompts show the Julep polkit action instead of a generic exec
- Custom Julep app icon (mint leaf on a glass tile, all hicolor sizes)

## [0.1.0] - 2026-12-21

First v1 release - all six tool pages and their CLI commands (full list in 0.1.0-alpha.1 … 0.1.0-alpha.5).

## [0.1.0-alpha.5] - 2026-12-21

### Added

- Drivers page and `julep drivers [--check]` CLI: NVIDIA driver version, amd_pstate, asus-wmi, keyboard backlight, fwupd firmware check via pkexec, connected AULA keyboard

## [0.1.0-alpha.4] - 2026-12-21

### Added

- System Info page and `julep info` CLI: OS, kernel, CPU, GPU, memory, disk, battery and uptime

## [0.1.0-alpha.3] - 2026-12-21

### Added

- Debloat page and `julep debloat` CLI: office/media/bare presets expanded against installed packages, per-package sizes, apt simulation to detect protected-package conflicts, confirmation dialog, pkexec purge

## [0.1.0-alpha.2] - 2026-12-21

### Added

- Cleaner page and `julep clean` CLI: scan of APT cache, autoremovable
  packages, journal, user cache (7+ days), thumbnails and Homebrew cache with
  sizes, confirmation before removal, root actions via pkexec, threaded run
  with a streamed log
- Setup page and `julep setup` CLI: component status checks and one-click
  re-apply of theme, window buttons, panel, CSS glass/contrast tweaks, menu
  Apple icon and Ulauncher autostart (fix assets embedded from `assets/`)

### Fixed

- Menu icon JSON patch wrote doubled quotes around the icon name (caught by
  unit tests)
- `.cargo/config.toml` pins the system pkg-config path so plain `cargo build`
  works next to Homebrew's pkg-config

## [0.1.0-alpha.1] - 2026-12-21

### Added

- Theme page and `julep theme` CLI: dark/light swap of theme, icons, dock
  and wallpaper via dconf, with a Plank restart (shared backend in
  `src/backend/dconf.rs`)
- GTK4 + libadwaita application shell: sidebar navigation with the six tool
  pages (Theme, Setup, Cleaner, Debloat, System Info, Drivers)
- UX design draft (FigCraft): 6 pages - Theme, Setup, Cleaner, Debloat,
  System Info, Drivers - in dark and light variants (`design/`)
- Rust project scaffold with clap CLI skeleton (`theme`, `setup`, `clean`,
  `debloat`, `info`, `drivers`)
- Specification documents: SPEC, ARCHITECTURE, UI-GUIDELINES, PRIVILEGES,
  DEBLOAT-PRESETS, CLEANER

### Changed

- Project renamed from `j-mint-tool` to `Julep`
