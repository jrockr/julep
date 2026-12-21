# Debloat

Removes optional software using presets, with a full preview.

- Presets (`office`, `media`, `bare`) are pattern lists expanded against
  installed packages (`libreoffice*` globs included)
- Every package is listed with its installed size and a checkbox before
  anything happens
- `apt-get -s purge` is simulated first: if the removal would take out a
  protected package (cinnamon, nemo, lightdm, mintupdate, kernel, …), the
  preset refuses and names the conflict
- Removal asks for confirmation and runs `pkexec julep __run apt-get purge -y
  <packages>` with a streamed log

CLI: `julep debloat` lists presets; `julep debloat --preset office --dry-run`;
without `--dry-run` it shows the package list and asks `[y/N]`.

Code: `src/pages/debloat.rs`, `src/backend/debloat.rs`,
preset policy in `docs/DEBLOAT-PRESETS.md`.
