# Drivers

Status rows for the hardware support stack.

- NVIDIA driver version (`/proc/driver/nvidia/version`, parsed from the
  "Kernel Module" line - open and classic module formats), or hardware
  present without a driver
- AMD P-State (`/sys/devices/system/cpu/amd_pstate/status`)
- ASUS WMI (`/sys/module/asus_wmi`)
- Keyboard backlight level (`/sys/class/leds/asus::kbd_backlight`)
- fwupd availability and a **Check firmware updates** button
  (confirmed, then `pkexec julep __run fwupdmgr get-updates`)
- AULA keyboard presence (`/dev/input/by-id`)

CLI: `julep drivers [--check]`.

Code: `src/pages/drivers.rs`, `src/backend/drivers.rs`.
