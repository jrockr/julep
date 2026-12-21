# Compatibility

Features grey out instead of breaking when the environment can't support
them.

- `backend::compat` reports each dependency as supported or limited:
  Cinnamon (6+ needed for the appmenu CSS), MacTahoe theme, Plank,
  Ulauncher, fwupd, Homebrew, pkexec and the session bus
- The Setup page shows a **Compatibility** group with the reasons
- Where a check fails, the affected control is disabled:
  - Theme: Apply/dropdown (no MacTahoe), dock sync (no Plank), icon sync
    (no MacTahoe icons)
  - Cleaner: the Homebrew row (no brew)
  - Debloat: package checkboxes of a preset whose removal would touch
    protected packages
  - Drivers: the firmware check button (no fwupdmgr)

Code: `src/backend/compat.rs`.
