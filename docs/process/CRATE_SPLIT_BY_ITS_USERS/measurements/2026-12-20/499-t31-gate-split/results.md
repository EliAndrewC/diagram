# What splitting l7r-gate into one program per area would save (499 T31, 2026-12-20)

The question (the GM, 2026-12-20: "Please measure how much that would save"): `l7r-gate` is one binary over nearly every gate crate. An
edit of any of them changes its store key (497 T90), so the tree builds and links all of it again. Cut into one program per area (lane,
land, task, checks, measure, reviews, the rest), a program whose own crate closure is unchanged would be served from the store. How
much of the day's l7r-gate build time would that save? The task: `specs/499-lane-builder-followups-7/tasks.md`, T31.

## Method

- **The asks.** Every `l7r-gate` line of `~/.cache/l7r-tools/store/asks.log` from its start, 2026-12-20T12:16Z, to 21:27Z: 116 asks
  (57 built, 43 served, 6 waited, 10 failed).
- **A build's seconds.** From the tree's `tool-build` Hold line for `l7r-gate` in `~/.cache/l7r-build-slots/holds.jsonl` to the
  ask's line. For the shared copy (`src`), from its `building <branch>'s <sha>` line in `~/.cache/l7r-tools/build.log`. The Hold
  line also gives the make target that asked. Six `land` failures took under 1 s each and are left out.
- **What differed.**
  - `src`: the diff from whichever earlier `src` commit that day changes the fewest gate lines.
  - A builder's tree (`b1` to `b9`): the task its reflog names at that moment, and every commit on develop or staging whose subject
    opens with that task, files outside a tool build's key left out.
  - Unknown, and counted as saving nothing: 14 builds had no task or commit to read (`b4` and `b9` are gone, and 492 T02, 494 T96
    and 499 T20 are not on develop). 7 more had no gate crate in their diff: their base was not kept yet, or they built edits their
    hand-in dropped.
- **The programs.** Today's crate graph (`graph.py`, path dependencies only, `graph.json`). Each area's program is its crates' closure,
  `rest` taking `checks` too, because `plan decide` lints through it.
  - Two variants: `cut`, the closures alone; and `wired`, where the task verbs and the hand-in still reach the lane crates as
    `rust/gate/src/lib.rs` does today (`task_verb` at :134-146, `land_or_hand_in` at :155-161).
  - The make target gives the programs an ask needs: builder-checks and process-refs `checks`; builder-done `land` (its `layout`
    is asked unbuilt); decide, plan-* and claims-owed `rest`; wait-reply `reviews`; task-time and guard-log `measure`; land `land`,
    `task` and `rest`; done `rest`, `checks` and `measure`; builder-brief `task`; a Hold with no target, every program. `src` builds
    every program whose closure changed.
- **A program's seconds** (`replay.py`; an ESTIMATE). Served: 0. Rebuilt: the build's seconds less a 6 s link, scaled by the keyed
  lines of the crates it must recompile (those changed, and those built on them, within the programs rebuilt) against the same count
  for the whole binary. Then add each program's own link, 6 s times its share of the binary's lines.
  - The 6 s is the `l7r-gate` link of the 2026-12-16 clean build
    (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-16/rust-compile-time/results.md`). It was not measured per build: this tree compiles
    nothing.

Run: `python3 graph.py <tree>`, then `replay.py`, `totals.py` (`totals.txt`) and `summ.py` (`builds.txt`, a line a build). The
row-level data is in `rows.json`.

## The programs

| program | crates in its closure | keyed lines | share of l7r-gate's 368.8k |
|---|---|---|---|
| lane | 41 | 326.6k | 89% |
| land | 33 | 267.3k | 72% |
| rest (with checks) | 28 + checks | 208.6k + | 57% + |
| measure | 19 | 186.6k | 51% |
| task | 21 | 182.5k | 49% |
| checks | 16 | 167.7k | 45% |
| reviews | 8 | 92.8k | 25% |

`land` reaches task, checks, measure and reviews; `checks` reaches reviews and the rest. No program is small.

## What the day's builds would have cost (12:16Z to 21:27Z)

| builds | count (known) | seconds | saved, `cut` | saved, `wired` |
|---|---|---|---|---|
| builders' trees | 44 (26) | 8,310 (median 172) | 2,131 | 1,278 |
| shared copy (`src`) | 17 (14) | 2,070 (median 99) | -71 | -143 |
| **all** | **61 (40)** | **10,380** | **2,060 (20%)** | **1,135 (11%)** |

- **Saved among the known builds**: 46% of the builders' seconds under `cut` (2,131 of 4,664) and 27% under `wired` (1,278).
  Applied to all 44 builder builds, that is 3,797 s and 2,277 s. The day's range is therefore 2,060 to 3,726 s (`cut`) and 1,135
  to 2,134 s (`wired`), the lower ends counting every unknown build as saving nothing.
- **Per builder task**: 20 builder tasks asked a build in the window, at 416 s each. A split saves 107 to 190 s of that (`cut`), or
  64 to 114 s (`wired`).
- **Served whole**: 2 of the 26 known builder builds (497 T84's `process-refs` and `builder-checks`, whose edit lay outside
  `checks`). The rest are still built, only smaller.
- **The shared copy loses**: it builds every program whose closure changed and links each, about 23 s of links where there was one
  of 6 s.

How often each program would have been rebuilt, among the known builds that asked it (`cut`): land 28 of 31, lane 13 of 14, task 8
of 14, rest 9 of 15, checks 13 of 22, measure 6 of 14, reviews 6 of 14. Under `wired`, land 30 of 31 and task 14 of 14.

Where the `cut` saving falls, by make target: builder-done 1,208 s, builder-checks 774 s, process-refs 90 s, decide 60 s.

## What it shows

1. **The split that saves the most is the seven-area `cut`.** It needs `task_verb`'s and the hand-in's calls into the lane moved out
   of their programs. As wired today the saving halves, because the land and task programs then hold the lane: 89% of the binary.
2. **The saving is mostly a smaller build, not a skipped one.** Every area's closure holds 25% to 89% of the binary, and the crates
   most often edited (checks 14 builds, rustc 12, core 10, task 9, land 9, lane_batch 9) sit low in it or in `land`'s closure.
3. **The shared copy's builds get slower**, by one link a program rebuilt.

## Limits

- **The link split is not measured here.** The 6 s link is a clean build's, from 2026-12-16, and each program's link is assumed to scale
  with its lines. The seconds saved for a rebuilt program are a line-proportional estimate, not rustc's work. A compiling
  measurement is filed.
- **A builder's edits at each build are taken as its task's whole diff.** That counts more crates changed than there were, so the
  share served is a lower bound.
- **Today's crate graph is used throughout.** Builds before 497 T92 (develop at 18:19Z) are mapped onto it by path: a file under
  `crates/task/` or `crates/land/` falls in that area's facade crate, so its area is right but its line counts are low.
- **21 of the 61 builds are unknown and are counted as saving nothing.**
- `asks.log` names neither the make target nor the task. Both were joined from the holds log and the trees' reflogs, so trees since
  removed (`b4`, `b9`) cannot be read.
