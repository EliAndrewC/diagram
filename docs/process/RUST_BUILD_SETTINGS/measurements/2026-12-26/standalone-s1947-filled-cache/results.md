# Is a tree served from a cache that promotion fills? (S1947)

2026-12-26. **Answer**: yes, once the key says nothing of the call that asks. A cold tree over a filled cache was served 76 of the 76 libraries it
asked for, in 2 min 28 s of processor time against 5 min 30 s with half of them served. Before that mend a library the fill had named was missed by every
build that only depends on it.

## Setup

Two scratch repositories of one commit (39a63caa2b, one constant added to `l7r_base` before each trial so that no earlier entry could answer), at two
paths, each with a target directory of its own, over the machine's real cache. The first (its registry says `check`) ran `test --own develop`: no crate had
changed, so all of its compiling is the fill. The second (registry: a task) then built the tests of `rust/gate/crates/lane_tier` from nothing. The program
was this task's. One run each, at a load of 40 to 96 on this machine, so read the counts and the processor time before the minutes.

## The three trials

| trial | first tree | second tree, cold: served of asked | its processor time |
|---|---|---|---|
| 1, as first built | 12 min 51 s, all from nothing | 35 of 76, stopped before its end | - |
| 2, `CARGO_PRIMARY_PACKAGE`, `CARGO_LOG` and `CARGO_HOME` out of the key | 12 min 37 s, all from nothing | 38 of 76 | 5 min 30 s |
| 3, `CARGO_SBOM_PATH` out too | 11 min 52 s, 86 libraries of ours after a change of `l7r_base` | **76 of 76** | 2 min 28 s |

- Trial 1's libraries were already the same: 51 of the second tree's 51 `.rmeta` files so far were the first's, byte for byte. So the one path did its
  work, and what missed was the key.
- **The cause**: sccache puts every `CARGO_` variable in a crate's key, a few apart. One file compiled by hand four times: with `CARGO_PRIMARY_PACKAGE` set it
  missed, with `CARGO_LOG` set it missed, with nothing moved it hit. The words and variables of one crate's compile, named by its call and as another's
  dependency, differ in two lines alone: `CARGO_PRIMARY_PACKAGE=1` and an empty `CARGO_SBOM_PATH`. The fill names our crates, a test build does not, so all of
  ours missed and the outside ones hit.

## What the fill adds to a promotion

- **From nothing, once**: 720 s (trial 2, 192 compiles, 108 of the 108 libraries standing after).
- **The largest move**, a change of `l7r_base`, on which every library of ours is built: 86 libraries, 424 s of building
  and 4 min more in line for a first compiler place; 3 min 52 s of processor time.
- **A usual move**: 18 libraries at the median, 30 at three quarters, 55 at the ninth tenth, none in 34 of 120. By the last 120 moves of `develop` to
  2026-12-26T14:27Z (`moves.py`): the libraries built on the crates a move changed, less those its own tests compile. At trial 3's cost a library, 4.9 s of building
  and 2.7 s of processor time, that is about 1.5 minutes at the median, 2.5 at three quarters and 4.5 at the ninth tenth, by proportion, at this load.
  Promotion's place is the critical one, so its wait in line is shorter than the trial's.

## Before the fill: the replay

Copying into a tree the libraries other trees happen to hold would have saved 4% of 52 tasks' compile minutes, 6% at most (the first builder's replay).

## Paths in the libraries

The libraries six trees had compiled since S1572 that still named their tree (`grep` of each `.rmeta`, 15:14Z): 22 of 127, 40 of 160, 60 of 81, 72 of 111, 55
of 162 and 32 of 142. In both scratch trees here: none.

## A builder's tool builds

`tool-cache on`, asked of the first tree, took 0.1 s, its server stood after it, and `tool-cache off` stopped it and wrote its line. A kept program older than the
step prints its usage, which the launchers do not take for settings.
