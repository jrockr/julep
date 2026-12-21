# Debloat Presets

Each preset is a package list with a human description. The GUI shows every
package, its installed size and its state before anything is removed.

## office - Office & docs

```
libreoffice*  thunderbird  simple-scan  drawing  thingy
```

## media - Media & chat

```
hexchat  transmission-gtk  rhythmbox  hypnotix  celluloid
sticky  warpinator  webapp-manager
```

## bare - Bare minimum

Everything above plus optional Mint extras:

```
media + office presets
mint-meta-codecs? (no - keeps playback working)
games from the default set
flatpak runtimes nobody uses (reported by `flatpak uninstall --unused`)
```

`bare` is flagged CAUTION in the UI: it is the aggressive option.

## Protected (never removed)

```
cinnamon  cinnamon-common  nemo  xed  lightdm  mintupdate  mintinstall
mintdrivers  timeshift  network-manager  linux-firmware  linux-image-*
flatpak  firefox  gnome-terminal/velocitty  plymouth  grub*
```

If a preset would pull in a protected package as a dependency, the removal is
refused and the conflicting package is named in the log.

## Preview rules

- Resolve the packages with `apt-get -s purge` (simulation) and parse the output
- Show: package, version, installed size, "will also remove" dependencies
- Require an explicit confirm; `bare` requires typing the preset name
