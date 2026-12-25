# The measurements of 17 December on, sorted (T39, FR-022)

Load this file when: you are building T49 or T68, or checking where one of these units goes. The units of 20 to 22 December are in
[`measurements-c/20-to-22-december.md`](measurements-c/20-to-22-december.md); what follows here holds for both.

**Result, 2026-12-22, at develop 0c5200a29f: 73 units, 472 files, 5.0 MB. All 73 are kept, none deleted.** Each is cited by a live
audit entry or decision, 33 by code or a build file too. That is no accident: the audit register refuses a saved measurement no entry names
(`rust/gate/crates/checks/src/checks/audit_register/measured.rs`), so FR-022's test for deletion, that nothing cites it, finds none here.

- **For T49, 8 units**, which go to five decisions and hold nothing a documentation tree refuses. T49 moved all 8 on 2026-12-23:
  - `PLAN_REVIEWED_BEFORE_TICK`: `489-t82-task-reviews`, `489-t90-reviews-after-clear`.
  - `BUILDER_SCHEDULING_POLICY`: `489-t93-fixed-cost`.
  - `DISK_SWEPT_BY_AGE`: `dead-builds`.
  - `MEASURED_MAX_BUILDERS`: `499-t09-pids-line`.
  - `BUILDER_CONTEXT_CAP`: `499-t15-builder-context`, `499-t16-context-cut`, `501-t80-context-cap-causes`.
- **For T68, 65 units**: 64 go to a feature. The other, `501-t89-dead-units`, goes to `DISK_SWEPT_BY_AGE` and holds a `.jsonl`.

## How each was sorted

- **Read**: each unit's records, from the opening through the method or the answer, its section headings and its list of files; where that
  left the home open, the end of the record, the citing passage or the commit that saved it as well. Scripts and tables were searched for
  paths, not read line by line.
- **Cited by**: every tracked file was searched for the unit's folder name (for `citation-trials` and `red-first`, which are not
  unique, with the date). `specs/`, the decisions' `refs.json`, `docs/generated/` and other measurements are left out of the column.
  In it, `audits/` and a decision's name stand under `docs/process/`, `gate:` is `rust/gate/crates/` and `guard:` is `rust/guard/`.
- **Goes to**: the decision, where one governs what was measured and the citing history, code or audit is about it. Else the feature of
  the task that made it. No decision covers the build slots, the crate splits, the compiler settings or the lane runner's memory: only
  audit entries do, so those units go to features. If one becomes a decision first, its units go there instead.
- **String or refused kind**: a string in code that names the unit, and files the hand-in from a documentation tree refuses. It takes
  `.md`, `.txt`, `.tsv`, `.csv`, `.json`, `.log`, `.py` and `.sh` (`rust/gate/crates/core/src/comment_form/only.rs`).

## What the moves must mind

- **Keep the date folder**: `measurements/<date>/<unit>/` under the new home. Records and scripts reach their neighbors by relative path.
- **Scripts that open another unit by path**, to be changed with it:
  - `497-t92-land-task-split/graph.py` opens `494-t16-shared-guard-split/graph.py`, which goes to another feature.
  - `compare.py` and `reprice.py` of `499-t32-gate-link`, and `census_join.py`, `edits.py` and `moved.py` of
    `499-t50-gate-build-seconds`, open `499-t31-gate-split` in the tree `light1`; `edits.py` and `moved.py` of `499-t69-base-move-utc`
    in the tree `b7`.
  - `replay.py` and `staging.py` of `499-t58-manifest-rebuilds` open 499 T31's and T50's units from the root.
  - `489-t93-fixed-cost/replay.py` finds the `Makefile` five folders up. Under a decision it is six.
- **Two help lines of the `Makefile`** (`slot-tell`, `tool-builds`) name a unit each, and `docs/generated/make-targets.html` is made from
  them.
- **The conversion trials** (`citation-trials`, five dates here) are still being written. The place is built in
  `.claude/workflows/close-out.js`, allowed by `rust/guard/shared/lane/src/coordinator.rs`, tested in
  `rust/gate/crates/wait_reply/src/wait_reply/close_out_dry/filed.rs`, and described in `docs/process/conversion-figures.md`. All change
  together. Each folder is one unit, so the one of 19 December, which serves 490 and 495, goes to 490, the first.
- **Open tasks name some of these units**, among them tasks of 489, 491, 494, 495, 497, 499 and 501. `git grep` for the old path in
  `specs/` before each move.
- **`499-t68-gate-first-trial` holds no figure of its own**: it was read 15 minutes after the trial began. It is kept because the audit
  entry cites it. It could go once 499 T72 has measured the trial and that entry says so.

## 2026-12-17

| unit | what it measured | live files that cite it | goes to | string or refused kind |
|---|---|---|---|---|
| `477-t694-critical-jobs` | promotion's compile time before the critical slot went from 3 compiler jobs to 8; the after half holds one light run | `audits/build-slot/part-2.md` | feature 477 | no |
| `477-t706-slot-wait` | what promotion waited for a build slot for: only its tool builds, once it had a slot of its own | `audits/build-slot/part-3.md` | feature 477 | no |
| `477-t730-runner-memory` | what the lane runner's 1.1 GB peak is: memory held by its allocator, 64 MB pieces at a time | `audits/lane-runner.md`, `gate:lane_base/src/arena.rs`, `guard:shared/lane/src/lane_log/tail.rs` | feature 477 | no |
| `477-t735-opt-level-cpu-crates` | test seconds of three crates built with no optimization and at levels 1 and 2 | `audits/declined-rust-compile-levers.md` | feature 477 | no |
| `477-t740-measure-split-rss` | compiler memory of the measure crate once cut in two | `audits/declined-rust-compile-levers.md` | feature 477 | no |
| `491-runner-run` | every test's own time, the first count of feature 491, and the seconds each of its tasks took off `runner::run` | `process-decisions/part-10.md` | feature 491 | no |

## 2026-12-18

| unit | what it measured | live files that cite it | goes to | string or refused kind |
|---|---|---|---|---|
| `489-t19-runner-arena-ab` | the lane runner's peak memory after the allocator cap: 1,091 MB against 1,146, so the cap failed its bar | `audits/lane-runner.md` | feature 489 | no |
| `489-t24-runner-thread-io` | bytes read and processor seconds a poll of the lane runner's threads | `audits/lane-runner.md` | feature 489 | no |
| `489-t57-lane-width` | how many builds would use a small-build lane two or three wide | `audits/build-slot/part-3.md`, `gate:rustc/src/rustc/slot.rs`, `guard:shared/base/src/mem_limit.rs` | feature 489 | no |
| `489-t62-tool-builds` | 251 builds of the project's own tools in builders' trees: why each ran, 15,117 s | `audits/build-slot/part-3.md`, `scripts/gates/l7r-gate.sh`, `scripts/hooks/lib/tool-source.sh` | feature 489 | no |
| `489-t70-own-crate-selection` | seconds saved by running only the tests a change reaches, by rule | `audits/declined-test-run-levers.md`, `gate:rustc/src/rustc/reaching.rs` | feature 489 | no |
| `489-t74-fourth-place` | waits and memory before and after a fourth wide build place | `audits/build-slot/part-4.md`, `gate:rustc/src/rustc/slot/room.rs` | feature 489 | no |
| `489-t82-task-reviews` | what the plan review blocks and costs, over 596 tasks | `PLAN_REVIEWED_BEFORE_TICK/history.md`, `audits/review-tier.md`, `reviewer-notes/part-17.md`, `gate:plan/src/plan/checklist.rs` | `PLAN_REVIEWED_BEFORE_TICK` | no |
| `489-t84-main-copies` | why 31 takings of `main` stopped in conflict: 16 held copies of commits already there | `audits/main-copies-by-steps.md`, `gate:land_carry/src/take_main/copies.rs` | feature 489 | no |
| `489-t86-no-edit-reruns` | why builders ran a slow check twice with no edit between | `audits/last-run-output.md`, `guard:session/src/guards/last_run_hooks.rs` | feature 489 | no |
| `489-t90-reviews-after-clear` | the 32 plan reviews asked again after a CLEAR: what had changed; all CLEAR | `PLAN_REVIEWED_BEFORE_TICK/history.md`, `audits/review-tier.md`, `gate:plan/src/plan/status/stubs.rs` | `PLAN_REVIEWED_BEFORE_TICK` | no |
| `489-t92-left-undone` | parts of 40 landed tasks left out without a word: 8 of 112 | `audits/builder-report-format.md`, `audits/review-tier.md`, `scripts/container/builder-report-format.md` | feature 489 | no |
| `489-t93-fixed-cost` | a task's fixed cost, and whether joining small tasks saves: not worth a rule | `BUILDER_SCHEDULING_POLICY/history.md`, `audits/builder-brief-command.md`, `guard:shared/queue/src/builder_queue/policy/departure.rs` | `BUILDER_SCHEDULING_POLICY` | no |
| `494-t16-shared-guard-split` | compiler memory and rebuilds if the shared and guard crates were cut, projected | `audits/declined-rust-compile-levers.md`, `guard:run_state/Cargo.toml`, `guard:session/Cargo.toml`, `guard:shared/base/Cargo.toml`, `guard:shared/base/src/names.rs`, `guard:shared/hooks/Cargo.toml`, `guard:shared/lane/Cargo.toml`, `guard:shared/queue/Cargo.toml`, `guard:shared/records/Cargo.toml`, `guard:tree_rules/Cargo.toml` | feature 494 | no |
| `494-t35-lane-measure-split` | the same after the lane and measure crates were cut | `audits/declined-rust-compile-levers.md` | feature 494 | no |
| `494-t40-after-split` | the same after the shared crate was cut in five | `audits/declined-rust-compile-levers.md` | feature 494 | no |
| `citation-trials` | minutes and tokens of conversion trials 1 to 3 (490 T01 to T03) | `audits/citation-trials.md` | feature 490 | string: the folder is built by code, not this date |
| `slot-queuing` | why pool trees sat idle, and whether a build's length can be told before it starts | `audits/build-slot/part-3.md`, `gate:lane_dispatch/src/dispatch/run/dry.rs`, `gate:rustc/src/rustc/slot/room.rs` | feature 489 | no |

## 2026-12-19

| unit | what it measured | live files that cite it | goes to | string or refused kind |
|---|---|---|---|---|
| `489-t47-express-lane` | why 708 one-crate builds waited for a wide place | `audits/build-slot/part-4.md`, `gate:checks/src/checks/guard_deps/outside_sets.rs`, `gate:rustc/src/rustc/kept/alone.rs`, `gate:rustc/src/rustc/slot/pool.rs`, `scripts/hooks/lib/build-slot.sh` | feature 489 | no |
| `494-t41-after-split` | compiler memory and rebuilds after the guard crate was cut | `audits/declined-rust-compile-levers.md`, `gate:measure_lane/src/measure/crate_split.rs` | feature 494 | no |
| `494-t92-joined-builds` | one joined compile call against several: no faster | `audits/build-slot/part-4.md` | feature 494 | no |
| `497-t30-coordinator-builds` | tool builds the coordinator's own commands waited behind: 392 in seven days | `audits/build-slot/part-5.md` | feature 497 | no |
| `497-t42-validation-repair-return` | how `main`'s repairs come back to `staging`: 429 takings, three ways replayed | `audits/main-copies-by-steps.md`, `gate:land_hand_in/src/hand_in/fixup/merge.rs` | feature 497 | refused: `.jsonl`, `.out` |
| `citation-trials` | minutes and tokens of the trials of 490 T81 and T84, then 495 T23, T46 and T52 | `audits/citation-trials.md`, `process-format.md` | feature 490 | string: the folder is built by code, not this date |
| `dead-builds` | how much of the build cache no code can use: 105.8 GB | `audits/dead-builds.md`, `guard:upkeep/src/guards/scratch_sweep_hooks/sweep/dead.rs` | `DISK_SWEPT_BY_AGE` | no |
| `red-first` | whether running new tests before the code tells a builder anything | `audits/red-first-dropped.md`, `reviewer-notes/part-17.md` | feature 494 | no |
