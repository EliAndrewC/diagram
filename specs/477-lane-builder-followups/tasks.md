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
- [ ] T122 a declared read reruns its whole crate: give the tests that read the tree a key of their own so a moved read reruns only them - 3,488 test runs over compiled-nothing builds, 32,844 s since 2026-11-27 (checks 9,072 s, task 8,414, lane 4,217, guard/shared 4,147, guard 2,646); price per-test reads before building (dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
- [ ] T151 lane: T146's other half, left on the round arbiter's ruling ask:lane-292-record-gate (no tooling fix for one occurrence) - a first-pass row naming no change and no file (lane-292's record gate, runner/run/unowned.rs's stop) leaves the batch open and every later hand-in restarts the runner into the same refusal (lane-292 attempts 1-3, 22:49-23:02, /diagram/.git/l7r-lane/attempts/lane-292-{1,2,3}.log; then 13 min of lane-hold, lane-end, lane-release); keep such a batch waiting until record-owed answers the units its row named - ask the arbiter again with this measured cost first
      research: rendering
- [ ] T193 the tier review of batch lane-328: finding f394 (edge, on f90e39e56b, 477 T187; carried, not fixed in place, 468 T165) - A task landed unticked from the snapshot's box leaves no record that its tick is owed; it is only said once in the landing's output (the builder's report: "A lane line or owed record for it is not built"). The box stays open on staging and develop, and on main once main takes the filing. So the work is landed while the box reads as open work that the scheduler can hand out again, and nothing prompts the `make tick` the ruling names. Fix: write an owed-tick record when such a task lands (a lane log line, or a queued tick), and have it applied, or at least surfaced, once main holds the box. Pin it with a test that the record is written and then cleared by the tick.
      research: rendering
- [ ] T197 a task BUILT INSIDE another (484 T03, 'Built here' in T13's section) is never met as a queue wait on develop: rust/guard/shared/src/builder_queue.rs's develop rule (477 T61) reads the waited task's own done commit, and a built-inside task has none, so 484 T04 and T05 (waits=T03) sat 'waiting on T03' for 9h42m while T13's ac4e4b9106 stood on develop, and make queue lists T03 itself READY; a built-inside task's wait should be met by its host's done commit on develop
      research: rendering
- [ ] T199 the tier review of batch lane-330: finding f396 (edge, on 62e0a9b7d8, 477 T195; carried, not fixed in place, 468 T165) - 477 T195's `lock` turns every failure of `flock_within` into `Lock(None)` and goes on, so the command writes the registry with no turn held. Decision 6 only covers the file that cannot be opened, where the registry write fails too and says why. But `flock_within` also returns `Err` when no `flock` child could be started before its deadline, which is the load case 464 T26 names. In that case the open worked, the registry write succeeds, and the command does the unguarded read-modify-write that lost four releases. This is most likely under load, which is also when turns run long. Fix: return `Lock(None)` only when the open fails. When the first wait ends in `Err` with the file open, carry on into the unbounded wait, as is already done for `Ok(None)`. Pin it with a test of `within_by`-style spawn failure followed by a turn that is still held.
      research: rendering
- [ ] T203 readers still treating a tick as a landing on main after T198 moved the tick to develop's promotion (ident TASK_TICK_BRANCH): rust/guard/shared/src/builder_queue/policy/on_main.rs lists a task whose last hand-in is on develop with its box open as 'owed its landing' (now owed its tick - the promotion's tick was refused), and rust/gate/crates/measure task_time (461 T247) counts a tick on main as a landing - reword or recount each against the develop tick
      research: rendering
- [ ] T201 roll-over (484 spec US4 scenario 3, filed by 484 T04): a feature's spec-kit records - specs/*/tasks-done.md, specs/*/plan-done.md and their archive parts specs/*/archive/{tasks-done,plan-done}/*.md - kept within the 20,000-byte bar: l7r_shared::speckit::archive folds at BOUND 65,536 bytes past a 1 MiB TRIGGER (archive.rs), so a part may reach 65,536 and a flat file 1 MiB (468's tasks-done.md 606,422 bytes, plan-done.md 668,458, 2026-12-08); docs/settings/md-rolling.jsonl names this task on those rows (rolls false) until it lands
      research: rendering
- [ ] T202 roll-over (484 spec US4 scenario 3, filed by 484 T04): research/to-download.md, the downloads tool's canonical list (rust/gate/crates/downloads/src/record/downloads.rs CANON, written by downloads add, ingest and sync), 400,672 bytes on 2026-12-08, kept within the 20,000-byte bar - a folder of parts its readers join, as docs/records/review-ledger/ is read; docs/settings/md-rolling.jsonl names this task on its row (rolls false) until it lands
      research: rendering
