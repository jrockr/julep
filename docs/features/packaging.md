# Packaging

`.deb` build for deployment.

- `packaging/build-deb.sh` - release build, stages the package and runs
  `dpkg-deb --build --root-owner-group`; output in `build/deb/`
- Contents: `/usr/bin/julep`, desktop entry, hicolor icons (32-512),
  polkit policy, compressed changelog
- Dependencies: `libgtk-4-1`, `libadwaita-1-0`, `pkexec`
- Install: `sudo apt install ./build/deb/julep_<version>_amd64.deb`

Polkit:
- `data/polkit/org.julep.Toolbox.policy` defines `org.julep.Toolbox.run`
  bound to `/usr/bin/julep` (`auth_admin_keep`)
- privileged work runs as `pkexec /usr/bin/julep __run <argv>`; the hidden
  `__run` command refuses to run unless it is root
- the branded prompt only applies to the installed binary

Icon:
- `data/icons/source/julep.svg` (mint leaf on a glass tile), rendered to
  `data/icons/hicolor/<size>/apps/julep.png`

Code: `packaging/build-deb.sh`, `data/`.
