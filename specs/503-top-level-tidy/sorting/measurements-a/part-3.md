# The measurements dated in November sorted - part 3 of 3

Part 3 of [measurements-a.md](../measurements-a.md), which says what each column means.

## 2026-11-28

| unit | files | what it measured | cited by | verdict and why | moved or deleted by |
|---|---|---|---|---|---|
| `461-t126-three-branches` | 9 | how often undoing one change meets a later one | nothing by path | keep: feature 461. The lane still ejects a change by a revert, the design this priced (T126) | T68: goes to a feature; holds `.out` |
| `461-t23-lane-first-batches` | 15 | the landing lane's first 8 batches | nothing by path | keep: feature 461. Three audit entries wait for it by task: `lane-batch-cap.md`, `lane-runner.md`, `lane-wake.md` (T23) | T68: goes to a feature; holds `.jsonl`, `.out` |
| `long-task-minutes` | 22 | where the minutes of nine long tasks went; 5.7 MB, most of it copied transcripts | `coverage-sources/part-2.md` | **delete**. No change is tied to it and nothing in force cites it, but 22 passages of the GM's words stand only here: they are copied out first ([gm-words.md](gm-words.md)). `coverage-sources/part-2.md` lists three of its files as matched lines: those rows go too | T47 |
| `review-blocks-classified` | 9 | what the plan reviews that blocked asked for, by kind | `audits/review-tier.md`, `reviewer-notes/part-8.md`, `reviews/src/reviews/tier_review.rs` | keep: `BUILDER_PRE_REVIEW`. The review tier's setting, by `audits/review-tier.md` (461) | T47 |
| `small-task-floor` | 7 | where the 6 to 9 minutes of a tiny task go | `Makefile`, `reviewer-notes/part-8.md`, `checks/src/checks/file_scale.rs`, `land_hand_in/src/hand_in/tests/phases.rs`, `land_run/src/phase.rs`, `measure_time/src/measure/task_time/handed.rs`, `rustc/src/rustc/fmtfile.rs`, `task_brief/src/builder_brief.rs` | keep: feature 462. Two of its cuts are built and cite it; the GM asked for it (462's `request.md`) | T68: goes to a feature |
| `t35-builders` | 17 | whether a fourth and a fifth builder land more | `audits/builder-count.md`, `measure_time/src/measure/sampler.rs`, `measure_time/src/measure/sampler/report/beside.rs` | keep: `MEASURED_MAX_BUILDERS`. Its history rests on it (461 T35); also serves the memory sampler | T47 |
| `t562-io-contention` | 27 | who writes to the disk, and what the waiting costs | nothing by path | keep: feature 462. `rustc/src/rustc/run.rs` gives its figure by task: 67% of the wait, T562 | T68: goes to a feature |
| `t563-fsync-tmpfs` | 10 | tests with git's disk flushes off, and with a temp directory in memory: 56.8 s, then 33.8 | `rustc/src/rustc/run.rs`, `rustc/src/rustc/tmpfs.rs` | keep: feature 462. Both are built and cite it (T563) | T68: goes to a feature |
| `t565-tmpfs-wrap` | 4 | the temp directory in memory, on and off, as built | nothing by path | **delete**. It shows the change worked; the reason in `tmpfs.rs` is `t563-fsync-tmpfs`'s figures | T47 |
| `t567-lane-drop-flake` | 6 | six logs of a test that failed under load | nothing by path | **delete**. The cause stands in `task_tree/src/builder_tree/standing.rs`, and nothing gives a figure from the logs | T47 |
| `t568-hooks-fsync` | 4 | the hook suites with git's disk flushes off: no gain seen | `tests/hooks/hookrun.sh` | keep: feature 462. `tests/hooks/hookrun.sh` says so and cites it (T568) | T68: goes to a feature |
| `t573-guard-wait` | 8 | how long a hook should wait for a guard build | `scripts/hooks/l7r-guard.sh` | keep: feature 462. The wait's knob in `l7r-guard.sh` (T573) | T68: goes to a feature |
| `t575-load-flakes` | 9 | a coverage run that went red with every test passing | `rustc/src/rustc/cover/red.rs` | keep: `COVERAGE_FLOOR_FULL`. Its rule `cut_profile_rerun` is made from this case (462 T575) | T47 |
| `t579-lint-placement` | 11 | where lint should run, and one compile for tests and lint | `reviewer-notes/part-7.md`, `rustc/src/rustc/lint.rs` | keep: feature 462. Declined on it, and `lint.rs` says so (T579) | T68: goes to a feature |
| `t584-cover-step` | 3 | three logs of a red coverage run naming its failing step | nothing by path | **delete**. They show the change worked; the case behind it is `t575-load-flakes` | T47 |

## 2026-11-29

| unit | files | what it measured | cited by | verdict and why | moved or deleted by |
|---|---|---|---|---|---|
| `461-closeout` | 1 | which of 461's open boxes were already built | nothing by path | **delete**. Evidence for ticks long made | T47 |
| `461-t162-builds` | 8 | builds that ran with no build slot | `measure_lane/src/measure/census.rs`, `scripts/hooks/lib/build-slot.sh` | keep: feature 461. The tools' build slot, and the census command made from its script (T162) | T68: goes to a feature |
| `461-t177` | 1 | whether four repairs were still needed: none was | nothing by path | **delete**. A check, done | T47 |
| `461-t207-tool-slots` | 4 | the tools' own builds as a share of all compiling: 51.9% | `scripts/hooks/lib/build-slot.sh` | keep: feature 461. The tools' build slot (T207); `461-t214-tools-share` runs its script | T68: goes to a feature |
| `461-t31-after` | 24 | the first day of three branches beside the reference night | `audits/likeness-test-bands.md`, `measure_time/src/measure/task_time/own_tests.rs` | keep: feature 461. `audits/likeness-test-bands.md` runs its script (T31) | T68: goes to a feature; holds `.gz` |
| `461-t83-us6` | 17 | which tasks were handed out against the scheduling order: 103 of 134 | nothing by path | keep: feature 461. `461-t243-like-restated` runs its scripts (T83); also serves BUILDER_SCHEDULING_POLICY | T68: goes to a feature; holds `.gz`, `.jsonl` |
| `464-closeout` | 1 | which of 464's open boxes were already built | nothing by path | **delete**. Evidence for ticks long made | T47 |
| `rust-analyzer-off` | 1 | the memory an editor plugin held: 3.0 GiB | `docs/gm-rulings/part-3.md` | keep: feature 461. The only record of a setting outside the repository, with the GM's words (T157) | T68: goes to a feature |
| `t582-lint-slot-waits` | 4 | the builders' waits for a slot while linting: 6.6 min in a day | `Makefile` | keep: feature 462. The Makefile's comment on why lint is not offered (T582) | T68: goes to a feature |

## 2026-11-30

| unit | files | what it measured | cited by | verdict and why | moved or deleted by |
|---|---|---|---|---|---|
| `461-t198-like-scan` | 4 | whether any 8 h window is like the reference night: none of 106 | nothing by path | keep: feature 461. `audits/likeness-test-bands.md` gives its figures by task (T198) | T68: goes to a feature |
| `461-t203` | 2 | which git commands of a session write files a guard should see | `tree_walk/src/tree/written.rs` | keep: feature 461. `tree_walk/src/tree/written.rs` (T203) | T68: goes to a feature |
| `461-t214-tools-share` | 6 | the tools' own builds once trees share one build | `task_tree/src/builder_tree/park.rs`, `scripts/hooks/lib/tool-source.sh` | keep: feature 461. The parked trees and the shared tools' build (T214) | T68: goes to a feature |
| `461-t242-net-load` | 5 | the reference night's load band with the gates taken out | nothing by path | keep: feature 461. `audits/likeness-test-bands.md` gives its figures by task (T242) | T68: goes to a feature |
| `461-t243-like-restated` | 29 | the likeness test with load left out, and what it then finds | `docs/gm-rulings/part-3.md`, `audits/likeness-test-bands.md` | keep: feature 461. `audits/likeness-test-bands.md` rests on it (T243). | T68: goes to a feature; holds `.gz`, `.jsonl` |
| `464-t145-builder-lint` | 6 | whether builders should lint, or the landing alone | `audits/check-tier-checks.md` | keep: feature 464. `audits/check-tier-checks.md` (T145) | T68: goes to a feature |
| `build-slots` | 13 | what limits the build slots to two: the processor, not memory | `audits/build-slot.md`, `audits/build-slot/part-2.md`, `rustc/src/rustc/kept/alone.rs`, `rustc/src/rustc/lint.rs`, `rustc/src/rustc/run.rs`, `rustc/src/rustc/slot.rs`, `rustc/src/rustc/slot/room.rs`, `rustc/src/rustc/target_lock.rs` | keep: feature 461. The slot code gives its figures (T249) | T68: goes to a feature |
| `lint-cold` | 8 | the memory of a first lint in an empty build directory | `audits/build-slot/part-2.md`, `rustc/src/rustc/lint.rs` | keep: feature 461. The small lane's width (T261) | T68: goes to a feature |
