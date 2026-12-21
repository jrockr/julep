# Cleaner Targets

Every target: what it touches, the command, risk level, root required.

| Target | Path / command | Risk | Root |
|---|---|---|---|
| APT cache | `apt-get clean` (/var/cache/apt) | low | yes |
| Unused packages | `apt-get autoremove --purge -y` | medium - lists packages first | yes |
| Journal logs | `journalctl --vacuum-time=2weeks` | low | yes |
| User cache | `~/.cache` (excluding running apps' dirs) | medium | no |
| Thumbnails | `~/.cache/thumbnails` | none - regenerated | no |
| Unused Flatpaks | `flatpak uninstall --unused -y` | medium | no |
| Homebrew cache | `brew cleanup` | low | no |

## Rules

- **Scan first**: show size and item count per target before any checkbox is
  enabled; sizes measured with `du`/`apt-get -s`.
- **Preview, then clean**: the Clean button lists exactly what will go.
- **Protect running state**: skip `~/.cache` entries of currently running apps.
- **Log everything**: each action streams its output into the page log.
- **Never clean**: downloads, documents, package lists in `$HOME`, Timeshift
  snapshots.
