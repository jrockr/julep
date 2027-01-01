# Julep

A Mac-inspired desktop toolbox for Linux Mint (Cinnamon) - applies the
macOS-like look and keeps the machine healthy.

> Named after the mint julep. The UX draft lives in [`design/`](design/) -
> 6 tool pages in dark and light (`design/screens/`).

## Screenshots

| | |
|---|---|
| ![Theme](docs/screenshots/0.png) | ![Setup](docs/screenshots/1.png) |
| ![Cleaner](docs/screenshots/2.png) | ![Debloat](docs/screenshots/3.png) |
| ![System Info](docs/screenshots/4.png) | ![Drivers](docs/screenshots/5.png) |

## Features

- **Theme** - one-click dark/light swap of the MacTahoe theme, icons, dock and
  wallpaper
- **Setup** - checks and re-applies the whole mac look (panel glass, menu fixes,
  Plank, Ulauncher)
- **Cleaner** - safe cleanup of apt, journal, caches, Flatpak and brew with a
  preview before anything is deleted
- **Debloat** - preset-based removal of optional software, with full package
  preview and a protected core desktop
- **System Info** - OS, kernel, CPU, GPU, memory, disk, battery at a glance
- **Drivers** - NVIDIA/AMD driver state, asus-wmi, fwupd updates, connected
  devices

## Build

```bash
cargo build --release
```

GUI dependencies (later phase): `sudo apt install libgtk-4-dev libadwaita-1-dev`

## Usage

```bash
julep                          # GUI
julep theme dark               # CLI - same features
julep clean --dry-run
julep debloat --preset office --dry-run
julep info
julep drivers
```

## Development

- Git flow: `main` (releases), `develop` (integration), `feature/*`,
  `release/*`, `hotfix/*`
- Conventional Commits, SemVer tags (`v0.1.0`)
- [`CHANGELOG.md`](CHANGELOG.md) follows Keep a Changelog
- Release ritual after **every** merged phase: move `Unreleased` into a new
  `[x.y.z]` section, bump `Cargo.toml`, commit `chore(release): vX.Y.Z`, add
  an annotated tag `vX.Y.Z`
- Specs: [`docs/SPEC.md`](docs/SPEC.md), architecture in
  [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), requirement IDs in
  [`docs/REQUIREMENTS.md`](docs/REQUIREMENTS.md), feature docs in
  [`docs/features/`](docs/features/)

## Security

- MIT licensed, source published - every line is auditable
- No network access at runtime: Julep only runs local system commands
- Root actions require polkit authentication and run as
  `julep __run <argv>` (argv arrays, never shell strings)
- CI checks dependencies with **cargo-audit** (RustSec advisories),
  **cargo-deny** (advisories, licenses, sources) and **Snyk** when a
  `SNYK_TOKEN` secret is configured
- **Dependabot** keeps Cargo dependencies and GitHub Actions current
- The `.deb` is built from tagged source with `packaging/build-deb.sh`
- Homebrew binaries used at runtime are optional and only invoked by name
  (`pkexec`, `apt-get`, `journalctl`, `fwupdmgr`, `plank`)

## License

MIT - see [`LICENSE`](LICENSE).
