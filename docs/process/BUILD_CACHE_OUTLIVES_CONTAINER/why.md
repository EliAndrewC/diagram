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
  - The limit: a drive unplugged and put back between two runs is not noticed, its folder kept.
- `tool_targets_outside`: of 3.8 GB in the tool builds' files in five minutes, 2.0 were in `target` (2026-12-29). They are made again from the
  source, so losing them costs one full rebuild and no call. The paths stay as they were, which a link of the whole folder would not leave.
- `lost_drive_is_no_red`: with promotion's folder outside, one loose cable would otherwise charge a sound change with a red.
  - How it is known: the marker or a small write fails once the run has ended red; or, for a drive that is back by then, the run named a disk's
    error. The second may take a test's own words for the drive's: that costs one run more, and the second run's red stands.
  - Why an hour at home (a GUESS): each move costs a full rebuild, and a loose cable would cost one a run.
  - The limit: a process that hangs on a dead drive ends no run, so nothing is asked; the stall watchdogs see it as any other.
- `build_names_drive`: a folder removed and made again stands on the laptop whatever the setting says, so the line is read from the folder.
