# 472 T25: the lane's cover step, its family builds split into slot wait and compile (measured 2026-12-03)

The question (472 T25): the lane's cover step builds its families one after another (`cover.rs` `covered_each` loops
`families`, each `build()` taking its own slot in its own `cover-<family>` target directory). How much of each build is a wait
for a build slot (`L7R_BUILD_SLOTS`) and how much compile? And what would building the families side by side, or sharing the
land tree's check-tier artifacts, save?

**The answer.** Compile, not the slot. Since 470 T76 (one wide slot at -j 10), over the 10 lane steps that built all five
families, the slot waits summed 383.5 s against 3,210.8 s of compile: **10.7%** of wait plus compile, 31.5 s a step at the
median against a compile of 286.7 s. The step's wall from its first wait was 345.4 s at the median.

| window (the land tree, make done, steps with a 10+ crate family) | steps | compile, median a step | slot wait, median a step | slot wait share, summed | wall, median |
|---|---|---|---|---|---|
| to 2026-12-02T11:00:52Z (-j 22, one slot), five families | 27 | 292.8 s | 0.0 s | 9.3% | 370.5 s |
| 470 T48 (-j 10, every wide slot) to 2026-12-03T00:47:39Z, five families | 4 | 259.7 s | 132.0 s | 27.5% | 411.0 s |
| since 470 T76 (-j 10, one wide slot), five families | 10 | 286.7 s | 31.5 s | 10.7% | 345.4 s |
| since 470 T76, every step with the 29-crate family (1-5 families) | 16 | 277.5 s | 42.0 s | 16.8% | 345.4 s |

Each family's compile since T76 (10 five-family steps; median / p90 / max, and the packages cargo compiled, median):

| family | compile | compiled |
|---|---|---|
| rust/gate (29 crates) | 139.4 / 340.3 / 340.3 s | 30 |
| rust/guard (guard + shared) | 65.7 / 107.4 / 107.4 s | 2 |
| rust/browser | 34.4 / 47.8 / 47.8 s | 2 |
| rust/embed | 33.1 / 68.1 / 68.1 s | 2 |
| rust/mode_a | 26.2 / 90.8 / 90.8 s | 6 |

The check on the attribution: on the 5 steps whose lane log matched (`lane-117.beside-1`, `lane-124.beside-1`, `lane-125-2`,
`lane-137.beside-1`, `lane-142.beside-1`), each log's `cover build of N crate(s) X s` (timed from `build()`'s start, before the
slot) equals the attributed slot wait plus the Phase span to 0.1-0.2 s a step. Nothing else waits before the compile.

## What is built twice

All five families are members of ONE workspace (`rust/Cargo.toml`), one lockfile, one feature table, built in five target
directories (`cover_dir`: one a family, the outermost `[package]` ancestor). What cargo compiles each step is workspace code alone
(the `compiled` counts are packages not `fresh`: 30, 2, 2, 2, 6), so:

- `l7r_shared` (76,249 lines) is compiled instrumented in every family's directory: five times a step. Its compile as a dependency
  is most of the browser and embed builds (3,476 and 1,178 lines of their own; 34.4 and 33.1 s).
- `mode_a`'s 6 are itself, `l7r_shared` and four gate crates (`core`, `pool`, `registry`, `research`) the gate family compiles too.
- Every outside dependency is fresh in each directory already: no step recompiles one.

## The levers, priced

- **Share the check tier's artifacts: worth about nothing.** What a step compiles is instrumented workspace code
  (`-C instrument-coverage --cfg=coverage` through the workspace wrapper, `workspace_only`); the check tier's `debug` directory
  holds the same packages uninstrumented, so no fingerprint matches, and the outside crates it could lend are fresh in every
  `cover-<family>` directory already. Declined.
- **The families side by side in two wide slots: about 134 s a step, upper bound.** max(the gate family, the other four summed)
  is 168.3 s at the median against 286.7 s one after another (1,343.5 s over the 10 steps), with no contention counted. It takes
  the second wide slot from every other tree for the length of the step - two wide holders peaked at 7.82 GiB of the 9.3 in 470
  T76's 2,271 samples - still compiles `l7r_shared` five times, and works against 472 T11 (a third slot for the waits). Declined
  in favor of the next.
- **One cargo call for the families that can share it: about 80 s a step (GUESS on contention), one slot.** Build `browser`,
  `embed`, `gate` and `mode_a` in one `cargo test --no-run` at -j 10 in one cover directory: `l7r_shared` compiled once, not four
  times, the four duplicated gate crates once, and one slot take where there were four. `guard` stays its own call: its
  dev-dependency turns on `l7r_shared`'s `test-env` feature (`guard/shared/Cargo.toml`), which resolver 2 would unify onto every
  crate's test build in a joined call, and a gate crate's tests then read a thread's env map, not the process's. Priced: the joined
  call at about the gate family's 139.4 s plus 10-20 s for the three small crates beside it (GUESS), and guard's 65.7 s, against
  286.7 s: about 75-85 s a step. At 10 five-family steps in 14.7 h (00:47Z-15:30Z), about 16 a day: 20-23 minutes of lane wall a
  day. **Filed** (see the decision entry). Falsifier: the joined build's compile not under the four builds' summed median; any
  crate's coverage verdict or missed lines changing against the separate builds of the same head; a memory sample past 470 T76's
  7.70 GiB with the joined build live.
- **The slot (472 T11's subject): at most 31.5 s a step** at the median since T76, of which the joined call alone removes the
  waits of three takes.

## Method

    cd <tree>/dev/measurements/2026-12-03/472-t25-cover-family-builds
    for w in "'' 2026-12-02T11:00:52" "2026-12-02T11:00:52 2026-12-03T00:47:39" "2026-12-03T00:47:39 9"; do eval set -- $w
      for f in all five; do python3 -I family_builds.py /diagram/.git/l7r-events /diagram/.git/l7r-lane/attempts "$1" "$2" $f; done
    done > out.txt

`family_builds.py` reads the land tree's (`diagram-backlog-land`, `/diagram/.worktrees/land`) `make done` Phase lines: a
`cover-build` span is the compile (t0 is after the slot is taken); a `slot-wait` line carries no step, so it is attributed to the
cover build whose t0 it ends at (within 1.5 s before). A step is a run of cover builds less than 60 s apart. The windows split at
470 T48's arrival in the lane's tree (11:00:52Z, from 470 T51's record) and 470 T76's commit (78fcce91ec, 00:47:39Z). Full output:
`out.txt`. The pre-T48 window has no lane log to match: every log older than 2026-12-02 19:49Z carries that mtime (a copy), so none
falls within the hour after its step. Line counts: `wc -l` over each
crate's `.rs` files.
