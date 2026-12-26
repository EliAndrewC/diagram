# The lane and measure crates split by their module graphs (494 T35, 2026-12-18)

The question: what does splitting `l7r_gate_lane` (87.5k lines) into seven crates and `l7r_gate_measure` (33.2k) into three do to compile
memory, to a typical edit's rebuild and to what is rebuilt above the edit? The task: `specs/494-lane-builder-followups-5/tasks.md`, T35.

## Method

494 T16's: a copy of the tree outside it, rustc 1.87.0, `-j 1`, one pass at a time, each workspace rustc under `/usr/bin/time -v`
(`wrap.sh`), two samples a pass. Before: `git archive cc9a896a54` (`before.sh`, `before-redo.sh`). After: this task's tree (`after.sh`). An edit puts a new
statement in one function's body. An edit pass follows a settled build of the same words, so nothing is recompiled for a changed feature set.
Every rustc is a row of `rss.tsv`, every pass a line of `runs.txt` with its load. The machine also ran other builders, load 13 to 60.

## Peak memory of the largest rustc, GB

| pass | before | after |
|---|---|---|
| lane's test build, clean | 1.19, 1.20 | 0.59, 0.59 (`lane_batch`, the largest of seven) |
| lane's library, clean | 0.56, 0.56 | 0.34, 0.34 (`lane_batch`) |
| measure's test build, clean | 0.64, 0.64 | 0.38, 0.38 (`measure_session`, the largest of three) |
| measure's library, clean | 0.48, 0.48 | 0.32, 0.31 (`measure_lane`) |
| test build after an edit of the batch step (`run.rs`) | 0.87, 0.87 | 0.54, 0.54 |
| test build after an edit of `segment.rs` | 0.83, 0.84 | 0.55, 0.55 |
| test build after an edit of `tool_yield.rs` | 0.44, 0.44 | 0.32, 0.32 |
| the `l7r_gate` binary after any of them | 0.69, 0.69 | 0.69, 0.69 |

## A typical edit's rebuild, wall seconds of the pass

| edit | the edited crate's test build: before | after | the binary: before | after | rustc runs for the binary: before, after |
|---|---|---|---|---|---|
| the batch step, `run.rs` | 17.9, 18.3 | 12.1, 8.5 | 43.7, 6.0 | 9.6, 8.8 | 3, 5 |
| `segment.rs` | 74.0, 19.6 | 4.7, 4.5 | not taken | 3.6, 5.6 | -, 3 |
| `tool_yield.rs` | 13.7, 18.3 | 3.3, 3.9 | 12.9, 6.1 | 6.5, 4.8 | 3, 4 |
| the lane's log, `lane_base/src/log.rs` | not taken | 4.2, 3.5 | not taken | 12.7, 16.4 | -, 9 |

The walls move with the load, so only the test-build column carries a claim; the binary's walls show no gain beyond the noise.

## What each commit recompiles

`replay.py` lays the 436 commits since 2026-12-04 that touched either crate over both layouts (`replay.txt`; `moved.json` maps each old file to
its new path). Mean lines recompiled a commit: 83.5k before, 51.9k after, 38% fewer. Commits recompiling at most 20k lines: 0 before, 121 after.
The mean largest crate recompiled after is 25.3k lines. Only `l7r_gate` depends on either from outside, before and after.

## The cut

The lane's 106 files were one import cycle, closed almost wholly by constants and small helpers; moved into `lane_base`, they leave a
graph with no cycle. Lines: `lane_base` 4.7k, `lane_dispatch` 15.9k, `lane_watch` 8.7k, `lane_tier` 9.3k, `lane_batch` 32.4k, `lane_runner` 6.5k,
`lane` 10.0k. `measure`'s modules were almost all independent: `measure_lane` 10.2k, `measure_session` 13.8k, `measure` 9.2k.

## What it shows

1. **The split is a memory lever and an edit-loop lever.** The largest test build's peak halves, and an edit's test build takes less time.
2. **`lane_batch` stays the largest at 32.4k lines**: the batch step, its fix-up and its snapshot
   are one module tree (`run.rs`), moved whole. A finer cut of it was not tried.
3. **An edit of `lane_base` rebuilds every lane crate** for the binary, nine rustc runs. It holds what rarely changes but for the log.

## Limits

- A first "after" run was thrown out: its copy lacked `.cargo/config.toml`, so it linked with GNU ld, whose memory hid the split (a 6.5k-line
  crate's test build read 0.82 GB). No figure of it stands here.
- The two clean test builds of one crate differ by up to 2x in time under the load. The peaks agree to 0.01 GB.
- The replay counts lines, not seconds, and gives a moved item's commits to the file it left.
- A small crate's test-build peak is mostly its link, so 477 T664's fit (0.22 GB + 11.8 MB per 1,000 lines) reads low for the small pieces.

## To rerun

`mkdir <W>/target`; `git archive cc9a896a54 | tar -x -C <W>/src`, `wrap.sh` and `run.sh` in `<W>`, `before.sh <W>`, `before-redo.sh <W>`; then `<W>/src` moved aside
and `after.sh <W> <tree>`. `replay.py <repo> <base rev> moved.json`.
