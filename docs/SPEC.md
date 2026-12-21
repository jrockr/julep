# Julep - Product Spec

Julep is a Mac-inspired desktop toolbox for Linux Mint (Cinnamon): one app that
applies the macOS-like look and keeps the machine healthy.

## Goals

- One-click MacTahoe theme setup and dark/light swap
- Safe system cleanup with preview before deletion
- Debloat presets that never touch the core desktop
- At-a-glance system and driver health

## Non-goals (v1)

- Other desktop environments (MATE, XFCE) or distros
- Package installation (only removal/cleanup)
- Scheduling or background services

## GUI - six pages

The window is a mac System-Settings-style layout: sidebar with the tool list,
content pane on the right. It follows the system theme automatically.

| Page | Behavior |
|---|---|
| Theme | Dark/Light preview cards, sync switches (icons, dock, wallpaper), Apply. Manual only - no schedule. |
| Setup | Status of every MacTahoe component (theme, icons, cursors, panel glass, menu, dock, Ulauncher, dark/light) with Check and Refresh buttons and a log. |
| Cleaner | Scan, sized checklist of cleanup targets, confirmation, per-action streaming log. |
| Debloat | Preset cards with full package preview and installed size, explicit confirmation sheet, removal via root. |
| System Info | OS, kernel, CPU, GPU, memory, disk, battery, uptime - copyable values. |
| Drivers | Status rows: NVIDIA driver, amd_pstate, asus-wmi, fwupd updates, backlight, connected keyboards. |

## CLI

```
julep                          # GUI
julep theme [dark|light]       # toggle when omitted
julep setup
julep clean [--dry-run]
julep debloat --preset office|media|bare [--dry-run]
julep info
julep drivers
```

## Acceptance criteria (v1)

- [ ] Theme page changes dark/light, icons, dock and wallpaper via dconf, and restart Plank
- [ ] Setup page reports each component and re-applies the CSS fixes
- [ ] Cleaner never deletes without a preview, and logs every action
- [ ] Debloat shows every package before removal and protects the core desktop
- [ ] Info and Drivers pages show live data
- [ ] CLI mirrors every GUI feature
- [ ] Every root action goes through pkexec with an explicit argv (no shell strings)
