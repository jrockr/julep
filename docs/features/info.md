# System Info

Read-only dashboard of the machine.

- OS (from `/etc/os-release`), kernel (`/proc/sys/kernel/osrelease`),
  CPU (`/proc/cpuinfo`), GPU (`lspci`), memory (`/proc/meminfo`),
  disk (`df`), battery (`/sys/class/power_supply/BAT0`) and uptime
  (`/proc/uptime`)
- All parsers are pure functions with unit tests

CLI: `julep info` prints the same list.

Code: `src/pages/info.rs`, `src/backend/system.rs`.
