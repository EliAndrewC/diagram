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
- [ ] T238 roll-over for specs/*/tasks.md and specs/*/plan.md (moved from 484 T63, outside 484's Scope: no tool roll over outside docs/ and dev/): make task-add and the tick's late split append to both, declared rolls:false in docs/settings/md-rolling.jsonl (lane-345 f416); the appending tools start the next part at the 20,000-byte bar so a baselined file with no finished text left is not refused (484 T56's filing was); about 120 reader and writer files, guards among them; also put this task's id in md-rolling.jsonl rows 7-8 in place of 'for lane-345 f416 (not yet filed)'
      research: rendering
- [ ] T244 a snapshot batch whose change the round arbiter holds (rust/gate/crates/lane/src/runner/run/snapshot/red.rs, its stop line) and whose revert cannot then be made on the candidate (held_out, 468 T176) writes only an owed line after the stop, so lane_log::state_of still reads the running batch stopped and its next ledger ask is not the lane's (477 T242 mended the revert path only); mark the hold's stop line, or write a gating line in held_out
      research: rendering
- [ ] T245 [ask:report-over-size-bar] feature-report's writer leaves every file within MD_BOUND: rust/guard/shared/src/speckit/archive/report.rs splits a report only past BOUND (65,536) and only when the feature has an archive/ folder, so 484's 27,274-byte report.md went out whole and turned lane-354 red on md-size; split at MD_BOUND (20,000), keep the index itself under it, split with or without archive/ - red first; then make feature-report F=484 WRITE=1 replaces the session's hand split. In the same hand-in: make building-programs and read the diff of docs/guidance/maps/building-programs/part-2.md and part-3.md (stale on staging) - commit them if only the tables re-render; if part-2 gets back the quotation 484 T49 (041d55beeb) replaced, carry T49's wording into the generator's source first
      research: rendering
- [ ] T246 name the tree-reading tests (readers) of the other crates with declared reads, as T122 did for checks (rustc/kept/readers.rs): task, lane, rust/guard/shared, rust/guard, rustc - their compiled-nothing reruns since 2026-11-27 were 773/316/345/277/211 runs, 8,414/4,217/4,147/2,646/1,865 s (docs/records/measurements/2026-12-07/477-t120-binary-key/record.md; task's specs/ read gone by T121, so price it again); price each crate's readers against its whole run first, as T122 did (checks: 75 of 407 tests, 2.69 s against 5.47 s median wall)
      research: rendering
- [ ] T247 the tier review of batch lane-355: finding f419 (edge, on d13cc4d3f0, 477 T240; carried, not fixed in place, 468 T165) - `make builder-next`'s new list (`sched_pass::stale`, called from `builder_queue.rs` at the new set-asides block) lists every kept pass aged 1-4 h without checking it still stands; a pass whose pick's state has changed stays in `sched-pass.json` until it lapses, so for up to 3 h the pick is offered while also said "set aside by a SCHED_OK over an hour". Fix: list only passes for which `sched_pass::standing` still holds at the pick's current state (as `held_over` computes it), or remove passes that no longer stand at the ranking, as lapsed ones already are.
      research: rendering
- [ ] T249 the Stop hook takes 10-33 s (the GM saw >45 s), almost all pool-idle-hooks: alone 22.4-60.7 s wall (9.8 s user + 7.1 s sys) against 1.2 s for the other six Stop guards (measured 2026-12-09 ~05Z under load 33-66 on 22 cores); it parses /diagram/.git/builder-pool.log (3.07 MB) and /diagram/.git/l7r-lane (~6 MB) on every turn and runs one git merge-base --is-ancestor per waiting hand-in (rust/guard/shared/src/lane_wake.rs:242); cache the parsed state keyed by the files' size and mtime and the refs it reads, answer the ancestry questions with one git rev-list call, and record each Stop guard's seconds in a timing row so the next regression shows; target under 2 s
      research: rendering
