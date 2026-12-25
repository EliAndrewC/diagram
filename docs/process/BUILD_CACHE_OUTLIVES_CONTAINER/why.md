A container's own disk goes with the container. A fresh one had cost the whole cargo cache, 163 GB by the count kept beside the folder's
line in `.gitignore`, and every tree then compiled from nothing.

- `caches_on_host_mount`: a mount changes where the bytes lie and not the path. The Makefile, a landing script and several guards write
  the cargo cache's path out, and the sweeps read the free disk at it, so all of them go on as they are.
  - The tool builds are kept for their disk too: the checkout has a partition of its own, and the container's disk is the host's main
    one, which was 87% full when that folder was added. With them kept, a new container's hooks also start on a built gate.
  - Where the setup falls short: `.tools-cache` has never been mounted. The container in use is older than its part of the line, and the
    folder was made only on 2026-12-25, empty. The next new container mounts it, but builds its tools again unless the builds are copied
    into it first; from then on they are kept.
  - Why the rest of `~/.cache` is left out is not recorded. `scripts/container/setup-dev-env.sh` installs what a session needs there.
  - The limit: a mount keeps what is in the folder and no more. What the disk sweeps take, or a hand empties, is built again.
