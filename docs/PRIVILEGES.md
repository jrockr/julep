# Privileges

## Model

Julep runs as the user. Only specific actions escalate, one at a time, through
`pkexec`:

```rust
pkexec(["apt-get", "purge", "-y", package])
```

- argv arrays only - never a shell string
- the command, its target packages and the exact argv are shown in the
  confirmation sheet before running
- stdout/stderr stream into the page's log panel, exit code included

## What needs root

| Action | Command | Why |
|---|---|---|
| Debloat removal | `apt-get purge -y <pkgs>` | dpkg database |
| Cleaner: apt cache | `apt-get clean` | /var/cache/apt |
| Cleaner: autoremove | `apt-get autoremove --purge -y` | dpkg database |
| Cleaner: journal | `journalctl --vacuum-time=2weeks` | /var/log/journal |
| Cleaner: flatpak | `flatpak uninstall --unused -y` | may write system runtimes |
| Drivers: fwupd check | `fwupdmgr get-updates` | polkit-guarded |

## What does not

- Theme/setup changes: dconf via the session bus + Plank restart
- Scanning sizes, listing packages, reading /proc /sys / lspci
- Cache cleanup under `$HOME` (~/.cache, thumbnails)
- brew cleanup

## Policy file

A polkit action (`data/polkit/org.julep.Toolbox.policy`) is installed once
during dev setup so prompts read "Julep" instead of a generic exec request.
Until then, pkexec falls back to the generic `org.freedesktop.policykit.exec`
action - fine for development.

## Safety

- dry-run first: every privileged action has a `--dry-run` CLI flag and a
  preview in the GUI
- no removal of protected packages (see DEBLOAT-PRESETS.md)
- the log records every executed argv
