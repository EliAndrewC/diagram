A container's own disk goes with the container. A fresh one had cost the whole cargo cache, 163 GB by the count kept beside the folder's
line in `.gitignore`, and every tree then compiled from nothing.

- `caches_on_host_mount`: a mount changes where the bytes lie and not the path. So whatever names the path goes on as
  it is, the sweeps' reading of the free disk included.
  - The tool builds are kept for their disk too: the checkout has a partition of its own, and the container's disk is the host's main one.
    With them kept, a new container's hooks also start on a built gate.
  - `.tools-cache` was first mounted by the container made on 2026-12-28, which started with tool builds made before it (`history.md`).
  - Why the rest of `~/.cache` is left out is not recorded. `scripts/container/setup-dev-env.sh` installs what a session needs there.
  - The limit: a mount keeps what is in the folder and no more. What the disk sweeps take, or a hand empties, is built again.
- `outside_by_setting`: one mount of the whole drive and a link a tree let the share change while the container runs; a mount for each tree
  would need it made anew.
  - Why a marker and a write: with the drive away its folder may stand empty, and an unplugged drive still answers some reads from memory.
  - Why a folder starts empty: cargo judges a file by its time, so a half-written one from an unplugged drive would pass as built. It costs
    a tree one full rebuild at each move.
  - Why not whole `l7r-tools`: ruled out on 2026-12-25, over comparisons of paths that a link breaks.
  - The limit: the drive is looked for before a builder starts, never during its work. One unplugged then fails that builder's builds, and
    one unplugged and put back between two builders is not noticed, its folder kept.
- `tool_targets_outside`: of 3.8 GB in the tool builds' files in five minutes, 2.0 were in `target` (2026-12-29). They are made again from the
  source, so losing them costs one full rebuild and no call. The paths stay as they were, which a link of the whole folder would not leave.
- `build_names_drive`: a folder removed and made again stands on the laptop whatever the setting says, so the line is read from the folder.
