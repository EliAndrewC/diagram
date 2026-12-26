# l7r-gate's link against its compile, the whole binary against the land and checks programs (499 T32, 2026-12-20)

The question (`specs/499-lane-builder-followups-7/tasks.md`, T32): 499 T31 (`../499-t31-gate-split/results.md`) priced a split of
`l7r-gate` into one program per area without compiling anything. It took the link as 6 s, the `l7r-gate` link of the 2026-12-16
clean build, and scaled each program's seconds by its lines. This record compiles. It times the tool-profile build of the whole
binary and of two areas' programs alone (land, checks) after one-line body edits of `core`, `checks` and `land_hand_in`, and splits
each build into rustc and the link with `cargo --timings`.

## Method

- **Source.** A `git archive` of this tree's HEAD (`fd0c685c06`, develop's tip) of `rust/` and `.cargo/`, unpacked at
  `/tmp/499-t32-src`. The copy's `.cargo/config.toml` (rust-lld) was kept, so every build linked as the pool's do.
- **The programs.** Three binaries, each built in its own `CARGO_TARGET_DIR`, so no build ever reused another's recompiled crates:
  - `whole`: `l7r-gate` itself (`-p l7r_gate --bin l7r-gate`), as `scripts/gates/l7r-gate.sh` builds it;
  - `land`: a scratch package `l7r_t32_land` whose `main` is `l7r-gate`'s, calling `l7r_gate_land::cli` alone, with no lane call
    (T31's `cut`). Its closure is T31's land area (land, land_base, land_hand_in and what they reach);
  - `checks`: a scratch package `l7r_t32_checks` calling `l7r_gate_checks::checks::cli` alone.
  The two scratch packages' sources are in `programs/`. They were never in the tree.
- **The edits** (`edit.py`). One line, `std::hint::black_box(<n>u32);`, as the first line of a non-generic function's body:
  `core`'s `own_tool::repeated`, `checks`' `checks::cli`, `land_hand_in`'s `hand_in::cli`. Each crate was edited three times: the line
  added, its value changed, the line removed. Each edit was followed by the three programs' builds (`run.sh`), so each crate has
  three builds a program (the task asked two).
- **A build** (`bench.sh`): `cargo build --offline --profile tool -j 4 --timings`, its wall seconds and the 1-minute load before and
  after in `results.tsv`. `units.py` and `compare.py` read cargo's timing report. `rustc` is the sum of the library units' seconds.
  `bin unit` is the binary's own unit: its `main.rs` (ten lines) and the link.
- **The cold build** of all three, one target, `-j 4`: 483 s, 92 units, 1,869 s of rustc. Its binary units: `l7r-gate` 2.30 s,
  `t32-land` 1.81 s, `t32-checks` 0.84 s.
- **Load.** The machine was shared with the pool's builders: load 21 to 65 on 22 cores, never quiet. The task asked a quiet load,
  and none came in the window. The spread of three builds of one edit is the noise; it is wide.
- **Series 1 is set aside** (`results-series1.tsv`). Its `checks` program shared a package with `land`, so cargo built land's crates
  into it too. Its first build after each target was copied to its own directory (`cp -a`) took 427 s (`whole`), 242 s (`land`) and
  260 s (`checks`) after a `core` edit. The same edit built in place took 44 to 56 s. A copied target's first build lost most of its
  incremental cache; nothing in the pool copies a target (`l7r-gate.sh` keeps one by the tree's name), so it is a caution for a
  measurement, not a lever.

Run: `run.sh` (it calls `edit.py` and `bench.sh`), then `python3 compare.py > compare.tsv`, `summary.txt` from `compare.tsv`, and
`python3 reprice.py 1.12 > reprice.txt`.

## The link

The binary's unit, `main.rs` and the link (seconds, the 27 edit builds):

| program | builds | median | min | max |
|---|---|---|---|---|
| whole (`l7r-gate`) | 9 | 1.12 | 0.82 | 8.49 |
| land | 9 | 1.13 | 0.57 | 3.91 |
| checks | 6 | 0.71 | 0.48 | 1.80 |

`checks` has 6: a `land_hand_in` edit builds nothing of it (0.1 to 0.8 s, cargo's check alone). The link is about 1 s, not 6 s.
It barely depends on the program's size: the land program (72% of the binary's lines) links in as long as the whole.

## The whole binary against one area's program

Means of the three builds of each edit (seconds; `compare.tsv` has every build):

| edit | program | wall | rustc (sum of units) | bin unit | T31's estimate |
|---|---|---|---|---|---|
| core | whole | 51.1 | 170.7 | 2.31 | 51.1 |
| core | land | 35.1 | 108.6 | 1.30 | 34.3 |
| core | checks | 13.8 | 26.9 | 0.63 | 17.7 |
| checks | whole | 20.4 | 33.0 | 3.61 | 20.4 |
| checks | land | 10.9 | 14.9 | 1.80 | 11.9 |
| checks | checks | 9.7 | 8.2 | 1.09 | 6.2 |
| land_hand_in | whole | 6.0 | 9.8 | 0.97 | 6.5 |
| land_hand_in | land | 5.0 | 4.0 | 1.72 | 4.4 |
| land_hand_in | checks | 0.3 | 0.0 | 0.00 | 0.0 |

T31's estimate is its `replay.py` formula on the whole binary's measured wall `W`: `(W - 6) x` the rebuilt crates' lines inside the
program over those inside the binary, plus `6 x` the program's share of the binary's lines; 0 where the edit is outside the program.

- **Summed over the three edits** the estimate is within 1% of the measurement for both programs: land 51.0 s measured against
  50.6 s, checks 23.8 s against 23.9 s.
- **A single build** is off by up to a factor of two either way (`checks` after a `checks` edit: 9.7 s measured, 6.2 s estimated;
  after a `core` edit: 13.8 s against 17.7 s), within the three builds' own spread at this load (`land` after `core`: 26.5 to 42.4 s).
- **The split saves what T31 said for these edits.** Rebuilt alone, the land program costs 69% of the whole after a `core` edit,
  53% after `checks` and 83% after `land_hand_in`; the checks program 27%, 48% and nothing.
- **Rustc, not the link, is the build.** The binary's unit is 2% to 16% of a build's wall (whole: 2.31 of 51.1 s after `core`).

## T31's day re-priced with the measured link

`reprice.py` reruns `replay.py`'s formula on T31's saved `rows.json` and `graph.json`, the link the one figure changed. At 6 s it
gives T31's own figures exactly (2,060 s `cut`, 1,135 s `wired`, the shared copy -71 s and -143 s), so the rerun is the same sum.

| link | builders' trees, `cut` | shared copy, `cut` | all, `cut` | all, `wired` |
|---|---|---|---|---|
| 6.00 s (T31) | 2,131 | -71 | 2,060 | 1,135 |
| 1.12 s (measured) | 2,146 | 44 | 2,191 | 1,314 |

- **The day's range**, scaled as T31 scaled it (the known builder builds' saved share applied to all 44): `cut` 2,191 to 3,868 s
  (T31: 2,060 to 3,726 s); `wired` 1,314 to 2,317 s (T31: 1,135 to 2,134 s).
- **The shared copy no longer loses.** T31 charged it about 23 s of links where there was one of 6 s. At 1.1 s a link it saves 44 s
  (`cut`) and 31 s (`wired`) over its 17 builds.

## What it shows

1. **The link is about 1 s**, a sixth of the 6 s T31 assumed, and it hardly shrinks with the program's size.
2. **T31's line-scaled per-program seconds hold** in sum: within 1% over the three edits for both programs. One build's figure is
   as noisy as the machine.
3. **The split's day saving moves up slightly**: 2,191 to 3,868 s (`cut`), 1,314 to 2,317 s (`wired`), and the shared copy's
   builds no longer get slower. 499 T37 and T38 stand as filed.
4. **A one-line edit's rebuild is far below what the builders' trees paid.** The whole binary rebuilt in 5.2 to 56.4 s here
   (`-j 4`), while T31's 44 builder-tree builds took a median 172 s. Where the rest goes is filed as 499 T50.

## Limits

- **Never a quiet load**: 21 to 65 on 22 cores, `-j 4`. The three builds of an edit spread by up to 60%.
- **One edit site a crate**, a body line in a non-generic function. An edit that changes what a crate exports, or a generic other
  crates instantiate, makes its dependents generate more code again (the 2026-12-16 record says so for `l7r_shared`).
- **Two programs of seven**, land and checks. The others were not built.
- **Three builds an edit**, not more; the means carry the load's noise.
