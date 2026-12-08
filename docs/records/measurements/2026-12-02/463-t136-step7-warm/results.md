# 463 T136: step 7's trees made and warmed (unit V1) - measured 2026-12-02

Load this file when: you are checking the measured lines of `specs/463-develop-branch-layout/migration.md` ("Step 7's trees"),
or pricing the first use of a tree under `/diagram/.worktrees/`.

## What was done

1. `make layout-move STEP=trees` (from the pool tree `diagram-backlog-t270`, 16:36Z) made the eleven trees
   `/diagram/.worktrees/{coordinator,b1..b6,check,land,review,pages}`, detached at `/diagram`'s `origin/main` then, `454d97c622`,
   each named FREE in `/diagram/.git/builder-pool.json`. 5 of 5 preconditions stood (`make layout-check STEP=trees`, exit 0).
2. The credential file was copied into each tree's own git directory by `migration.md`'s three lines ("Owed by steps 7 and 8"),
   mode 600. Its text was never read; its presence was checked with `test -f` and its mode with `stat -c %a` alone: 11 of 11
   present, mode 600.
3. Each tree was warmed in turn by `warm.sh`, one build at a time, never two (16:37Z to 17:36Z):
   - the tool build: `scripts/gates/l7r-gate.sh layout shape` in the tree (the coordinator's run asked `layout main`, a usage
     error, exit 2: the build runs before the command, so the build is the same), then `scripts/gates/l7r-gate.sh rust` (its
     usage, exit 2, after `l7r-rust` is built). The first call built both binaries: `l7r-rust`'s mtime is `l7r-gate`'s in every
     tree (`tool-binaries.out`), and the second call took 0.4 to 0.8 s (b3's 42.7 s is its wait on the tool build's lock or slot).
   - the guard's test build: `make rust-test CRATE=rust/guard ONLY="t136_warm_builds_no_test"` - the checks' own build of the test
     binaries, with a name filter no test matches, so no test ran (854 filtered out). It exits 2 by design ("ran no test of
     rust/guard"), after the build.
   - before each build, the sampler's last sample (`memline.sh`: `mem_use.used` against `mem_use.line`, the handout line) was read,
     and the build waited while it was past the line: four builds waited 15 s each (`waited_s`). The disk floor
     (`L7R_DISK_FLOOR_GB`, 15) was checked against the free space less the build's expected size (3, 1 and 9 GB): it stood for
     every build (171 GB free at the last), so no tree was left cold.

## The figures (`warm.tsv`, `du-trees.out`, `df.out`)

Load was 20 to 61 on 22 cores throughout (other sessions' builds and the lane), so these are minutes under the real load, not idle.

| tree | tool build (min) | guard's test build (min) | both (min) | D4 expected cold (min) | cache (MB) | D4 expected disk (GB) |
|---|---|---|---|---|---|---|
| coordinator | 3.3 | 2.5 | 5.8 | 6 | 1,752 | 4 |
| b1 | 3.1 | 2.1 | 5.2 | 6 | 1,752 | 16 |
| b2 | 3.3 | 2.7 | 6.0 | 6 | 1,752 | 16 |
| b3 | 4.0 | 2.8 | 6.9 | 6 | 1,752 | 16 |
| b4 | 2.8 | 2.6 | 5.4 | 6 | 1,752 | 16 |
| b5 | 2.4 | 2.6 | 5.0 | 6 | 1,752 | 16 |
| b6 | 2.7 | 1.4 | 4.1 | 6 | 1,752 | 16 |
| check | 2.4 | 1.9 | 4.3 | 13 | 1,752 | 13 |
| land | 2.5 | 2.5 | 5.1 | 12 | 1,752 | 14 |
| review | 3.4 | 1.6 | 5.0 | 4 (GUESS) | 1,752 | 3 (GUESS) |
| pages | 2.4 | 1.9 | 4.3 | 4 (GUESS) | 1,752 | 3 (GUESS) |

All eleven: 57.0 minutes of builds and 60 s of waits on the handout line (the run's wall clock 16:37:41Z to 17:35:59Z, 58.3 min), 19,272 MB of cache
(each tree: `tool` 1,206, `debug` 547, `l7r-alone` 1). Free space on `/diagram`'s volume fell from 190 to 171 GB.

## What the figures say against D4

- **The two builds' minutes match D4 for the pool trees and the coordinator** (4.1 to 6.9 min against 6). The tool build here, 2.4
  to 4.0 min, is the fresh trees' 2.0 to 3.7 min of T135; the guard's test build, 1.4 to 2.8 min, is its 2.3 to 2.5.
- **check's and land's D4 minutes (13, 12) are larger because they count those roles' own first builds** - the correctness
  tier's 35 crates, the landing's lint and coverage - which step 7 does not warm (D4: the two builds only). Those are paid at the
  role's first use and counted there.
- **The disk is far under D4's lines** (1.75 GB a tree against 3 to 16 GB): D4's lines are the old caches grown over days of use
  (coverage, every crate's debug build, old incremental sessions), while a tree warmed by the two builds holds only them. A tree
  grows toward D4's figure as it is used; the sweep's floor governs that growth, not step 7.
- **review's and pages' GUESS minutes held** (5.0 and 4.3 against 4); their disk GUESS (3 GB, a tool profile alone) was high: the
  tool profile is 1.2 GB fresh, since the old caches' 2.2 to 3.2 GB hold older builds beside the current one.

## Commands

- `warm.sh <out.tsv> <role> ...` (this directory), run as `warm.sh warm.tsv coordinator`, then `warm.sh warm.tsv b1 b2 b3 b4 b5 b6
  check land review pages`; its per-build output is `logs/<role>-<build>.log`.
- `du -s --block-size=1M <role> <role>/*/` in `~/.cache/l7r-cargo-target` (`du-trees.out`); `df -B1G /diagram ~/.cache` (`df.out`);
  `ls -l` of each tree's `tool/l7r-gate` and `tool/l7r-rust` (`tool-binaries.out`).
