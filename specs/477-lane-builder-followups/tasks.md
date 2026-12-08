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
- [ ] T161 a late note's box T<n><letter> (tick/late.rs, e.g. 481 T07a) is no task to the tools that read ids as T and digits: the queue's is_task (rust/guard/shared/src/builder_queue.rs:151) leaves it out of make builder-next's ranking, make builder-done ALSO= refuses it (builder_done/also.rs into_msg) and a 'Built here: T07a' line is never read (policy/on_main.rs task_at), so a hand-in that builds such a box cannot name it - found by 477 T159; and a batch fix-up's done line (no handed_in, e.g. r342's beed8e9b3e) is no hand-in to lane_log::hand_ins, so a Built here: line in a fix-up's message is never read either
      research: rendering
- [ ] T162 the tier review of batch lane-300: the fix-up e7acf5b1eb's own finding f374 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - `bare_key` decides which feature a bare id belongs to by which feature's box is open now, so its answer changes as boxes get ticked, and that tick goes through with no gate. Take a fix-up whose done line spans 477 and 481 and that writes a bare `Built here: T40` for 481's T40 while 477's T40 is also open. Today that reads as ambiguous and nothing is owed. Once 481's T40 is ticked some other way (by hand, or by its own hand-in), 477's T40 is the only open one, so the fix-up's line is read as 477's T40, and `owed_tick.rs` ticks an unbuilt task. The fix also makes this worse in one case. Under the old leading-feature reading, a bare id meant for the leading feature, whose box is already ticked, was owed nothing. Now it moves to another spanning feature's open box with the same number. The pool log has one real case of this shape: r229's fix-up 5405ca032a (done line spanning 470, 468 and 463, its message saying bare `Built here: T115`). It is safe only because T115 is ticked in all three features on main today. The fix: call a bare id ambiguous when more than one spanning feature has that id at all, open or ticked (tasks.md and tasks-done.md), not only when more than one has it open. Or have builder-done refuse a bare `Built here:` id in a fix-up whose done line spans features, so the form with the feature is required. Add a test where the intended box is ticked and the other feature's box with the same number is open, expecting nothing owed.
      research: rendering
