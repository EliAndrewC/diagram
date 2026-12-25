The build caches are kept in folders of the main checkout on the host, so a rebuilt container starts with them

- `caches_on_host_mount`: two folders of the main checkout, both ignored by git, are mounted into the container by the `container-mounts`
  line of the root `CLAUDE.md`: `.cargo-cache` at `~/.cache/l7r-cargo-target`, every tree's cargo builds, and `.tools-cache` at
  `~/.cache/l7r-tools`, the built `l7r-gate`, `l7r-rust` and `l7r-guard`. A new cache that is dear to build again is added to that line
  and to `.gitignore`. Nothing else under `~/.cache` is kept.

The line is read only when a container is created, and a folder that is not there is not mounted: the launch warns and goes on. So
make the folder first, then add it to the line; it holds from the next new container.

**Escape**: none; nothing here refuses a call.
