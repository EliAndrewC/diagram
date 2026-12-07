# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (470 T86) T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after 470 T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T31 a snapshot batch whose red is the base's (477 T30's base_red, rust/gate/crates/lane/src/runner/run/snapshot/red.rs) still lands nothing: its changes wait on the main-<tip> repair (snapshot.rs quiet) rather than land past a red origin/main already carries; landing them needs the gate to excuse a red the base shows in the same units, as 464 T150 excuses base lint debt (lane-253: 3 changes held 24.4 min, red in rust/guard/shared/src/speckit/tasks.rs cover-run from dd2ebaec16)
      research: rendering
- [ ] T106 dev/guard-messages.tsv still holds 237 recorded wordings no suite renders (251 of 734 rows dead against the check tree's full store of 2026-12-07 08:09, 166 PASS 60 BASELINE 25 FAIL; coordinator-hooks 37, clone-sync-hooks 35, pool-idle-hooks 26, gate-write-hooks 18...; workflow-hooks' 14 pruned by 477 T101): drop them after a full make hooks-test with the prune T101 added (l7r-guard messages prune <tree store> dev/guard-messages.tsv, or make guard-messages SUITE=<guard> PRUNE=1 a guard at a time); 10 rows of checks-hooks and set-down-hooks have no rendering in that store, so their state is unknown
      research: rendering
- [ ] T109 [bugfix] pool-idle's Stop records a SCHED_OK and blocks anyway when its pick is a feature-less repair: guard-log 15:28-15:30Z (2026-12-07) shows escaped/SCHED_OK then blocked/tree-idle at the same second, three times, over ' r326 (repair r329)' (the pick's name opens with the empty feature's space), so no line clears the stop and the session loops; match the pick with its feature empty, red-first with this pick
      research: rendering
- [ ] T121 narrow rust/gate/crates/task's declared read specs/ - one test (research_boxes.rs's live-tree test, every specs/*/tasks.md) makes every tick or task-add rerun all of task's tests: 773 compiled-nothing reruns, 8,414 s since 2026-11-27, 616 runs and 7,217 s of them at check-tier (move that test to checks, which reads ., or give it its own key; dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
- [ ] T122 a declared read reruns its whole crate: give the tests that read the tree a key of their own so a moved read reruns only them - 3,488 test runs over compiled-nothing builds, 32,844 s since 2026-11-27 (checks 9,072 s, task 8,414, lane 4,217, guard/shared 4,147, guard 2,646); price per-test reads before building (dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
