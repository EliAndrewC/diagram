# 463 T135: step 7's trees, their expected cold builds and disk (D4) - measured 2026-12-02

Load this file when: you are checking the D4 lines of `specs/463-develop-branch-layout/migration.md` ("Step 7's trees"), or
pricing a tree made with a cold build cache.

Nothing was built and nothing was deleted: every figure reads the event logs, the pool log, or the cache by `du` and `stat`.
Units: `du` figures are MB (2^20 bytes, `--block-size=1M`) and the GB in the record is that over 1,000, rounded; `df` is GiB.

## Where a new tree's cache goes

`scripts/gates/l7r-gate.sh` line 25: `TARGET=${L7R_GATE_TARGET:-$real/.cache/l7r-cargo-target/${TREE##*/}}`. A tree at
`/diagram/.worktrees/b1` builds into `~/.cache/l7r-cargo-target/b1`, a directory that does not exist today, so all eleven start cold.

## The cold builds

The caches were emptied together on 2026-11-28 between 13:19Z and 13:45Z (eight caches born then, `profile-births.out`, `stat
%w`), all building at once, so those intervals are not clean readings. Three trees were made fresh later, alone
(`pool-make-events.out`, the pool log's `make` rows):

| tree | made (pool log) | `tool/` born | first crate build | tool build at most | then |
|---|---|---|---|---|---|
| `-b2` | 2026-11-28 20:06:40Z | 20:06:48Z | 20:10:05Z | 3.3 min | `lane` 74.7 s (31 units), `shared` 73.4 s: the guard's test build 2.5 min |
| `-b3` | 2026-11-28 20:39:57Z | 20:40:01Z | 20:43:43Z | 3.7 min | `lane` 66.5 s, `shared` 71.8 s: 2.3 min |
| `-check` | 2026-11-29 03:06:47Z | 03:06:51Z | 03:08:48Z | 2.0 min | the correctness tier's first build of all 35 crates, 686 s summed (11.4 min) |
| `-land` | (since 2026-11-27) | 2026-11-28 13:29:54Z | 13:36:23Z | 6.5 min, under the eight-cache load | first lint and coverage builds to 13:41:40Z, 5.3 min |

"At most": the interval from the tool profile's birth to the tree's first crate-build phase also holds the builder's own
latency between commands. T520 timed the tool build alone, cold, at 94-98 s (load 4-12;
`dev/measurements/2026-11-27/t520-cache-working-set/results.md`, (b)).

Tool rebuilds since the `tool-build` phase was first logged (2026-11-29 23:03Z; `tool-builds.out`): a rebuild of 10 s or more of
`l7r-gate` has a median of 33.5 s and a longest of 509 s, and `l7r-guard` 32.5 s and 600 s. These are incremental builds under load.
They are not cold builds, and they are recorded here only to show that a warm tree's tool build is not free either.

Pre-warm (`prewarm.out`): 8,656 phases since 2026-11-26 19:14Z. 20 of them compiled 20 or more units (a crate family's first build in
a tree), with a median of 38.4 s and a longest of 83.1 s. A tree pays these on first use of each family, and the D4 lines do not count them.

## The disk (`du-trees.out`, `du-profiles.out`, 2026-12-02 15:59Z; `df.out`)

| cache | MB | of which |
|---|---|---|
| `diagram-backlog` (the clone: coordinator) | 3,900 | tool 2,244, debug 1,638 |
| `-b1` | 16,094 | debug 7,400, tool 2,685, coverage 6,000 |
| `-b2` | 16,205 | debug 7,443, tool 2,666, coverage 6,086 |
| `-b3` | 9,999 | debug 5,107, tool 2,592, coverage 2,290 |
| `-t269` | 17,182 | debug 7,840, tool 2,697, coverage 6,628 |
| `-t270` | 14,278 | debug 8,423, tool 2,708, coverage 3,127 |
| `-t271` | 15,016 | debug 7,523, tool 2,871, coverage 4,614 |
| `-check` | 13,263 | debug 10,046, tool 3,204 |
| `-land` | 14,205 | coverage 7,705, debug 3,810, tool 2,670 |
| `-review`, `-pages` | none | no cache directory |
| the rest (`diagram` 2,246, `wt` 2,070, `wt64` 1,134, `callgrind` 1,170, `-land-tooling` 318, three of 11 MB or under) | 6,951 | no tree of step 7's |

All: 127,093 MB. Free: 193 GiB of 461 (`df -B1G`). The six pool trees: 10.0 to 17.2 GB, median 15.6 GB.

`-review`'s last rust phase was 2026-11-25 09:51Z, and its cache has since been swept. No event row names `-pages`. Both lines
are therefore a GUESS: a tool build alone (the fresh trees' 2.0 to 3.7 min, written as 4 min) and a `tool` profile alone (2,234 to
3,204 MB in every real cache, written as 3 GB).

## The figures written (migration.md, "Step 7's trees")

| role | cold (min) | disk (GB) | from |
|---|---|---|---|
| coordinator | 6 | 4 | the tool and guard builds of `-b2`/`-b3`; the clone's cache |
| b1 to b6 | 6 each | 16 each | `-b2`, `-b3`; the six pool trees' median |
| check | 13 | 13 | `-check` |
| land | 12 | 14 | `-land` |
| review | 4 (GUESS) | 3 (GUESS) | a tool build and profile alone |
| pages | 4 (GUESS) | 3 (GUESS) | as review |

Fully grown, the eleven come to about 133 GB. While they grow, the old caches (127 GB) stand until the sweep's dead-tree rule
takes them, against 193 GiB free.

## Commands

- `du -s --block-size=1M */` and `du -s --block-size=1M diagram-backlog*/*/ diagram/*/` in `~/.cache/l7r-cargo-target`; `df -B1G
  /diagram ~/.cache`.
- `stat -c %w` of every profile directory (`profile-births.out`).
- `grep -h '"src":"rust"' <clone>/.git/l7r-events/*.jsonl | python3 -I dev/measurements/2026-11-27/t520-cache-working-set/b-build-phases.py <tree> <since>`
  for `b2`, `b3`, `check` and `land` (`first-builds.out`, the first 40 rows each). The check tree's 686 s is the first `build`
  phase per crate after 03:06Z.
- `tool-builds.out` and `prewarm.out`: the `tool-build` and `prewarm` phases of the same logs, grouped by inline Python (the
  commands' text is the T135 report's).
- `grep '"event":"make"' <clone>/.git/builder-pool.log` (`pool-make-events.out`).
