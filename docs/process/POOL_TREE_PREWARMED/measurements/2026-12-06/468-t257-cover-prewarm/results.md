# 468 T257: 468 T254's fix-up coverage pre-warm on the first 3 fix-ups after it landed

Measured 2026-12-06 ~13:20Z by the T257 builder in `/diagram/.worktrees/b2`. Only logs were read; nothing was built or run.
T254 (with T255) reached main in the landing commit 9c4db3aec7 (2026-12-06T05:48Z). The window starts at 05:40Z, as the
coordinator's `make fixup-reruns SINCE=2026-12-06T05:40:00Z` started it, and holds 3 fix-ups: r274 (lane-225), r277 (lane-226)
and r279 (lane-229).

## Method

- **Fix-ups and their builds:** 468 T235's two scripts, run in place on the new window (not copied):
  - `dev/measurements/2026-12-05/468-t235-fixup-cover-prewarm/fixups.sh 2026-12-06T05:40 > fixups.txt`
  - `.../first_run.sh < fixups.txt > first_runs.txt`
  - A fix-up's window runs from its pool-log `brief` to its tree's next `release`. In it are each pre-warm Phase line (crate,
    compiled, seconds) and each `make crate-checks` `cover-build` Phase line.
- **What each pre-warm asked and did:** the pool log's `prewarm` line (since T255 it says `--cover` and the log's name), and
  that log, `/diagram/.git/worktrees/<tree>/prewarm-<repair>.log`, saved whole as `prewarm_logs.txt`. Warmed is the count of
  its `its coverage build is warm` lines.
- **The builder's coverage minutes:** `make fixup-builders SINCE=2026-12-06T05:40:00Z > fixup-builders.txt` (each run's
  `cover-build` and `cover-run` steps), and `make fixup-reruns SINCE=2026-12-06T05:40:00Z > fixup-reruns.txt` (each batch's reds).
- **The baselines:**
  - 468 T235 (`dev/measurements/2026-12-05/468-t235-fixup-cover-prewarm/results.md`): 0 coverage builds warmed in 2 of 2 fix-ups,
    and the first coverage run a median 114 s, 23 of 29 cold (10-58 crates compiled).
  - 468 T220 (`dev/measurements/2026-12-05/468-t220-fixup-time/split.txt`, its per-class Phase sums): the lint+coverage class's
    `crate-checks/cover-build` 33.8 min and `cover-run` 19.7 min over 11 fix-ups, and the coverage class's 8.6 and 3.9 over 4.

## How many coverage builds each pre-warm warmed

| repair | tree | reds (fixup-reruns) | `--cover` | red crates asked first | coverage builds moved | warmed | left | how it ended |
|---|---|---|---|---|---|---|---|---|
| r274 | b2 | lane lint; guard lint; guard/shared lint + cover-run | yes, `prewarm-r274.log` | lane | 34 | **21** | 13 | at its 900 s ceiling (L7R_PREWARM_CEILING) |
| r277 | b1 | lane, measure, guard lint; measure, guard cover-run; 2 prose | yes, `prewarm-r277.log` | lane | 34 | **34** | 0 | all done, 14.8 min after the brief |
| r279 | b1 | review f301 scope (no crate) | yes, `prewarm-r279.log` | none | 6 | **2** | 4 | the tree moved (the builder's hand-in, 20 s after the brief) |

**Verdict: T254 works.** Its pre-warms warmed 21, 34 and 2 coverage builds, against 0 and 0 before (T235). In r274 and r277
the builder's first `lint-fix` cut the test builds short, as T235 found. The coverage builds went on past it ("its 33 coverage
build(s) go on until a coverage run starts").

## The builder's coverage runs, against T235 and T220

| repair | brief to first cover-build | first coverage run: crates, compiled, s | cover-build min (runs) | cover-run min |
|---|---|---|---|---|
| r274 | 21.7 min | guard/shared, 1, 67 s | 2.8 (3: 67 s, 1 s, 103 s, each `guard/shared` alone) | 0.8 |
| r277 | 23.6 min | guard + measure, lane, 3, 58 s | 1.0 (1 run, 2 lines) | 0.6 |
| r279 | - (a review fix-up, no coverage run) | - | 0 | 0 |

- **First coverage run:** 67 s and 58 s, against T235's median of 114 s. Both compiled only the crates their builders had
  edited (r274's `lint-fix` of guard and shared at 06:20; r277's edits of guard, measure and lane). T235 had 23 of 29 cold, at
  10-58 crates each. T235 named the edited crate's own compile as the floor no pre-warm can reach (`guard/shared` 60-104 s), and
  both runs are at that floor.
- **Cover-build per fix-up:** 2.8 and 1.0 min (mean 1.9), against T220's 3.07 min per lint+coverage fix-up (33.8 / 11). Every
  r274 cover-build was `guard/shared` alone. Its third (103 s) followed a further edit of that crate, so none of r274's 2.8 min
  was left to warm.
- **Cover-run:** 0.8 and 0.6 min, against T220's 1.79 per lint+coverage fix-up. This is the tests' run, not a compile, so the
  pre-warm does not explain it. It is recorded, not credited to T254.
- **The saving:** about 50 s off each coverage fix-up's first run (114 s to 58-67 s). That is in line with T235's ceiling of
  roughly 46 min a day at 2026-12-05's 29 fix-ups. Two coverage samples are too few to restate that daily figure.

## Found

- **Reds appended to the repair after the pre-warm started are never asked first** (filed as **468 T276**). The red crates
  after `--cover` are read once, at handout, from the open repair entry (`builder_tree/prewarm.rs` `kept_by`), and the lane
  appends to that entry while the gate is still running. Lane alone was the known red set when each pre-warm started: r274's at
  06:12:30, its other reds appended 06:13:21; r277's at 07:42:24, measure and guard lint appended 07:44:02 and the coverage reds
  07:44:28 (`lane.jsonl`). `repairs.jsonl` r274 and r277 now hold all 5 and 7 units. So r274 asked lane first and not guard or
  guard/shared, and r277 asked lane first and not measure or guard. Reading the brief's RED line or the gate's reds when the
  pre-warm starts would leave r277 unchanged; the running pre-warm has to take the reds appended later and move their coverage
  builds to the front of its queue.
  - **The cost here was 0.** The queue order reached those crates 5.7 min (shared, r274), 7.5-7.8 min (guard) and 13.2 min
    (measure, r277) after the brief, inside leads of 21.7 and 23.6 min.
  - **It would cost at a shorter lead.** At T235's median lead of 7.8 min, measure's coverage build (54 s) would have been left
    to the builder.
- **The reading is a repeat** (filed as **468 T277**). T235 and T257 both did it by hand, from T235's scripts and a `cat` of each
  log. Under the rule that a repeat analysis becomes a `measure` subcommand, it belongs beside `make fixup-builders`. This task
  changes no source, so it is filed rather than built.
- **Not filed:**
  - r274's pre-warm stopped at its 900 s ceiling with 13 coverage builds not run. The builder needed none of them; its crates
    were warmed first or second.
  - The pre-warm's CPU share against the builder's own `lint-fix` runs, which overlapped it 06:12-06:27Z (r274) and 07:42-07:57Z
    (r277), was not measured. No log here separates the two.

## Not measured

- Only 2 of the 3 fix-ups ran coverage. r279 was a review-only fix-up handed in 20 s after its brief.
- Both coverage fix-ups had leads over 20 min, three times T235's median. A short-lead fix-up, where the pre-warm and the
  builder race, has not yet been seen.

## Reproduce

```
docs/process/POOL_TREE_PREWARMED/measurements/2026-12-05/468-t235-fixup-cover-prewarm/fixups.sh 2026-12-06T05:40 > fixups.txt
docs/process/POOL_TREE_PREWARMED/measurements/2026-12-05/468-t235-fixup-cover-prewarm/first_run.sh < fixups.txt > first_runs.txt
make fixup-builders SINCE=2026-12-06T05:40:00Z > fixup-builders.txt
make fixup-reruns SINCE=2026-12-06T05:40:00Z > fixup-reruns.txt
for p in b2/prewarm-r274.log b1/prewarm-r277.log b1/prewarm-r279.log; do echo "=== /diagram/.git/worktrees/$p"; cat /diagram/.git/worktrees/$p; done > prewarm_logs.txt
```
