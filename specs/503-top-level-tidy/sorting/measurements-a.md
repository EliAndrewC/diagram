# The measurements dated in November sorted

Load this file when: you are moving or deleting a unit of `docs/records/measurements/2026-11-*` (503 T47, T68), or checking a verdict on one.

**Result, 2026-12-22 (503 T37, FR-022): 90 units, 875 files. 26 go to a decision, 47 to a feature, 17 are deleted (80 files).**
T47 took 33 of them on 2026-12-22, 16 moved and 17 deleted; 57 wait for T68.

A unit is one thing, `<date>/<name>`: a folder with its script and figures, or a loose file.

## How each was judged

- **Read**: each unit's own record, or its scripts and output where it has none, and the lines that cite it.
- **Cited by**: every file that names the unit's path, by `git grep`, but for the finished specs, `docs/records/`, generated pages, and the
  index of measurements (`process-decisions/part-6.md` and `part-7.md`), which names nearly all of them. Paths are written without
  `docs/process/`, `rust/gate/crates/`, `rust/guard/shared/` or `rust/guard/`.
- **Cited by its task**: some comments give a record's figure and name the task alone ("643 ms", 451 T384). The code rests on that record as
  much, so it is kept, and the verdict column says where. A comment that names a task and gives no figure from its record does not count.
- **Kept**: something in force rests on it, or a kept unit runs its script.
- **Deleted**: nothing in force rests on it. Most show that a change worked once, where the reason and a test now stand in the code.
- **Where it goes**: the decision it was made for, where one in `docs/process/` covers it; else the feature whose task made it. Where it serves
  several it goes to the first, and the line names the others.

## What T47 and T68 need to know

- **T68 has most of the kept ones.** A documentation tree's hand-in takes the usual measurement files in `docs/process/<IDENT>/measurements/`
  alone, so whatever goes to a feature waits. So does a unit with a file kind that hand-in refuses, or one a string in code names.
- **Each unit's line in the index changes with it.** For a deleted unit the words stay, since they are all that is left of the finding; the
  path goes, and the commit that last held it is named.
- **Units that must stay findable from each other**: `461-t01-night-tokens`, `461-t31-after`, `461-t83-us6` and `461-t243-like-restated` run
  each other's scripts by path; `feature-unify` runs `cargo-hashes`; `t505-wave-wait` runs `t490-part-read`; `t508-prefilter-stream` runs
  `t507-part-cost`; `461-t214-tools-share` runs `461-t207-tool-slots`.
- **Two units are named `edit-hook`**, of 2026-11-26 and 2026-11-27. They go to different places; keep the date in the path.
- **Decisions still in the old layout** (they have a `decision.md`): `AGENT_WAVE_THROUGH_WORKFLOW`, `BUILDER_BRIEF_FROM_TOOLING`, `CHECKS_DECIDE_THEN_FREEZE`, `GM_ESCALATIONS_FILTERED`, `MEASURED_MAX_BUILDERS`, `PLAN_READ_BY_SECTION`, `POOL_TREE_PREWARMED`.
- **The GM's words**: `2026-11-28/long-task-minutes` quotes him many times, and 22 of those passages stand nowhere else. They are in
  [gm-words.md](measurements-a/gm-words.md), with how they were found. **T47 deletes that unit only once each is in a dated rulings file.** The
  same search found no such passage in the other 16 deleted units. Of the kept ones, `2026-11-29/rust-analyzer-off` quotes him, and
  `docs/gm-rulings/part-3.md` has those words as well.

## Where the kept ones go

To a decision:

- `AGENT_WAVE_THROUGH_WORKFLOW`: `2026-11-27/t488-wave-marks`, `2026-11-27/t505-wave-wait`
- `BUILDER_BRIEF_FROM_TOOLING`: `2026-11-25/talk-measures`, `2026-11-26/builder-brief-replay`, `2026-11-27/builder-brief-clone`
- `BUILDER_PRE_REVIEW`: `2026-11-28/review-blocks-classified`
- `CHECKS_DECIDE_THEN_FREEZE`: `2026-11-27/t387-hold-writes`, `2026-11-27/t489-dead-hold`, `2026-11-27/t490-part-read`, `2026-11-27/t507-part-cost`, `2026-11-27/t508-prefilter-stream`
- `COMPILER_RUNS_SUPERVISED`: `2026-11-27/hung-test-runs`
- `COVERAGE_FLOOR_FULL`: `2026-11-28/t575-load-flakes`
- `DISK_SWEPT_BY_AGE`: `2026-11-27/t278-variants`, `2026-11-27/t515-prune`, `2026-11-27/t520-cache-working-set`
- `GM_ESCALATIONS_FILTERED`: `2026-11-26/escalation-levers`
- `MEASURED_MAX_BUILDERS`: `2026-11-26/builder-count`, `2026-11-28/t35-builders`
- `PLAN_LINTED_BEFORE_REVIEW`: `2026-11-26/plan-review-rounds`
- `PLAN_READ_BY_SECTION`: `2026-11-27/plan-reads`, `2026-11-27/t536-record-readers`
- `POOL_TREES_KEPT_BUSY`: `2026-11-27/tree-idle`
- `POOL_TREE_PREWARMED`: `2026-11-26/prewarm-link`, `2026-11-27/prewarm-keys`
- `ROUND_ARBITER_RULES_AT_TRIPWIRE`: `2026-11-27/edit-hook`

To a feature, in its own `measurements/` folder:

- `specs/449-rust-codebase/`: 6
- `specs/451-time-retro-and-efficiency/`: 17
- `specs/461-landing-lane/`: 16
- `specs/462-efficiency-backlog/`: 7
- `specs/464-develop-to-main-tier/`: 1

## The lines

- [part-1.md](measurements-a/part-1.md): 2026-11-25 and 2026-11-26
- [part-2.md](measurements-a/part-2.md): 2026-11-27
- [part-3.md](measurements-a/part-3.md): 2026-11-28 to 2026-11-30
- [gm-words.md](measurements-a/gm-words.md): the words of his that T47 copies out first
