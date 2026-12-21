# Requirements Register

Stable requirement IDs for Julep. Status: **Done** (implemented and merged),
**Verified** (additionally confirmed by a test or live run).

| ID | Requirement | Status | Where |
|---|---|---|---|
| REQ-GUI-001 | The app is a GTK4 + libadwaita window with a sidebar of six tools: Theme, Setup, Cleaner, Debloat, System Info, Drivers | Verified | `src/gui/` |
| REQ-GUI-002 | The UI is mac-inspired and follows the system dark/light theme | Verified | `docs/UI-GUIDELINES.md` |
| REQ-GUI-003 | An About dialog (name, version, icon, description) is reachable from the headerbar menu | Done | `src/gui/window.rs` |
| REQ-CLI-001 | The CLI mirrors every GUI feature: `theme`, `setup`, `clean`, `debloat`, `info`, `drivers` | Verified | `src/main.rs` |
| REQ-THM-001 | Switch the desktop between MacTahoe Dark and Light (theme, window borders, GTK) | Verified | `src/backend/dconf.rs` |
| REQ-THM-002 | A dropdown lists the installed MacTahoe variants | Done | `src/pages/theme.rs` |
| REQ-THM-003 | Icons, dock and wallpaper can be synced or left alone | Done | `src/backend/dconf.rs` |
| REQ-SET-001 | Setup lists eight components with applied/missing/not-installed status | Verified | `src/backend/setup.rs` |
| REQ-SET-002 | Check updates the badges in place and shows an N/8 summary | Done | `src/pages/setup.rs` |
| REQ-SET-003 | Refresh re-applies the look, then re-checks | Done | `src/pages/setup.rs` |
| REQ-SET-004 | `julep setup --check` prints the status without changing anything | Verified | `src/main.rs` |
| REQ-CLN-001 | The cleaner scans target sizes before anything is removed | Verified | `src/backend/cleaner.rs` |
| REQ-CLN-002 | Nothing is deleted without an explicit confirmation | Verified | `src/pages/cleaner.rs` |
| REQ-CLN-003 | Every action is logged with its command and result | Done | `src/backend/cleaner.rs` |
| REQ-CLN-004 | Root targets run through pkexec with an argv array | Done | `src/backend/pkexec.rs` |
| REQ-CLN-005 | On completion a notification reports the recovered space | Done | `src/pages/cleaner.rs` |
| REQ-DEB-001 | Debloat presets show every package with size and a checkbox | Verified | `src/backend/debloat.rs` |
| REQ-DEB-002 | Presets never remove protected core packages (checked by apt simulation) | Verified | `src/backend/debloat.rs` |
| REQ-DEB-003 | Removal is confirmed and executed via pkexec | Done | `src/pages/debloat.rs` |
| REQ-DEB-004 | Debloat offers Select all / Select none | Done | `src/pages/debloat.rs` |
| REQ-INF-001 | System info shows OS, kernel, CPU, GPU, memory, disk, battery, uptime | Verified | `src/backend/system.rs` |
| REQ-DRV-001 | Drivers shows NVIDIA, amd_pstate, asus-wmi, backlight, fwupd, AULA status | Verified | `src/backend/drivers.rs` |
| REQ-DRV-002 | The firmware check is confirmed and run via pkexec | Done | `src/pages/drivers.rs` |
| REQ-UX-001 | Every executing action asks for confirmation first (GUI dialog, CLI prompt or `--yes`) | Done | `docs/features/confirmations.md` |
| REQ-SEC-001 | Privileged commands are argv arrays - never shell strings | Verified | `src/backend/pkexec.rs` |
| REQ-SEC-002 | The hidden `__run` helper refuses to run as non-root | Verified | `src/main.rs` |
| REQ-SEC-003 | A polkit action (`org.julep.Toolbox.run`) is bound to `/usr/bin/julep` | Done | `data/polkit/` |
| REQ-SEC-004 | CI scans dependencies for vulnerabilities (cargo-audit, Snyk when a token is set) | Done | `.github/workflows/ci.yml` |
| REQ-SEC-005 | CI enforces a dependency policy: advisories, licenses, sources (cargo-deny) | Done | `deny.toml` |
| REQ-SEC-006 | Dependabot keeps Cargo and GitHub Actions dependencies current | Done | `.github/dependabot.yml` |
| REQ-QUA-001 | Every backend parser or pure function has a unit test | Verified | `cargo test` (25 tests) |
| REQ-QUA-002 | `cargo test` passes before a phase is merged | Verified | `docs/ARCHITECTURE.md` |
| REQ-PKG-001 | A `.deb` ships binary, desktop entry, icons and polkit policy | Verified | `packaging/build-deb.sh` |
| REQ-PKG-002 | The icon is a custom mac-style mint-leaf tile in all hicolor sizes | Done | `data/icons/` |
| REQ-DOC-001 | Specs live in `docs/`: SPEC, ARCHITECTURE, UI-GUIDELINES, PRIVILEGES, DEBLOAT-PRESETS, CLEANER | Verified | `docs/` |
| REQ-DOC-002 | Every feature has its own document in `docs/features/` | Done | `docs/features/` |
| REQ-DOC-003 | The changelog follows Keep a Changelog | Done | `CHANGELOG.md` |
| REQ-GIT-001 | Git flow: `main`, `develop`, `feature/*`, `release/*`, `hotfix/*` | Verified | `README.md` |
| REQ-GIT-002 | Every released phase is tagged `vX.Y.Z` (annotated) | Verified | `git tag` |
| REQ-CMP-001 | Missing environment features are shown in a Compatibility group with reasons | Done | `src/backend/compat.rs` |
| REQ-CMP-002 | Controls whose feature is unsupported are greyed out | Done | `docs/features/compatibility.md` |
| REQ-DSN-001 | All design artifacts live in `design/` (FigCraft file, renders, screens) | Done | `design/` |

## ID rules

- Format: `REQ-<AREA>-<NNN>` (GUI, CLI, THM, SET, CLN, DEB, INF, DRV, UX,
  SEC, QUA, PKG, DOC, GIT, DSN)
- IDs are never reused or renumbered; a dropped requirement is marked
  **Dropped** with the reason instead of being deleted
