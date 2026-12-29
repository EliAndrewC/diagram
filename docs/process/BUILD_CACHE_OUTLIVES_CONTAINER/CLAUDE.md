The build caches are kept in folders of the main checkout on the host, so a rebuilt container starts with them

- `caches_on_host_mount`: two folders of the main checkout, both ignored by git, are mounted into the container by the `container-mounts`
  line of the root `CLAUDE.md`: `.cargo-cache` at `~/.cache/l7r-cargo-target`, every tree's cargo builds but those of
  `outside_by_setting`, and `.tools-cache` at `~/.cache/l7r-tools`, the built `l7r-gate`, `l7r-rust` and `l7r-guard`. Nothing else
  under `~/.cache` is kept.
- `outside_by_setting`: the builder trees that the setting `builds-outside` names have a link where their folder in
  `~/.cache/l7r-cargo-target` would stand, to one of the same name on the external drive (`builds-outside-at`). As a tree is handed to a
  builder, the drive is looked for by its marker and a small file written, synced and read back. With no drive the tree gets a plain folder
  on the laptop at once; any other move waits until no process uses the folder. A moved folder starts empty. A tool's tree (`land`,
  `check`, `check-develop`) never moves. To change the share: `make tiers SET=builds-outside="b1 b2" REASON="<why>"`, `none` for all inside. What the
  value is judged by: `.settings/sheets/builds-outside.md`.
- `tool_targets_outside`: the two folders the shared tools are compiled in, `target` and `side/target` of `~/.cache/l7r-tools`, are links to the
  external drive's `l7r-tools/` while it is there and `builds-outside` is not `none`. Each build looks first, as a tree's hand-out does. With no
  drive, or one lost under the build, it takes an empty folder on the laptop and goes on. The kept programs that calls run stay on the laptop.
- `build_names_drive`: each build's line in the event log says, as `drive`, the drive its folder is really on: `laptop`, or the external
  drive's folder. `measurements/by-drive.sh <from> <to>` sets the same compiles on the two side by side.

The mounts' line is read only when a container is created, and a folder that is not there is not mounted: the launch warns and goes on. So
make the folder first, then add it to the line; it holds from the next new container.

**Escape**: none; nothing here refuses a call.
