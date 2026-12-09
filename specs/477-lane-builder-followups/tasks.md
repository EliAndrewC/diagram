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
- [x] T193 the tier review of batch lane-328: finding f394 (edge, on f90e39e56b, 477 T187; carried, not fixed in place, 468 T165) - A task landed unticked from the snapshot's box leaves no record that its tick is owed; it is only said once in the landing's output (the builder's report: "A lane line or owed record for it is not built"). The box stays open on staging and develop, and on main once main takes the filing. So the work is landed while the box reads as open work that the scheduler can hand out again, and nothing prompts the `make tick` the ruling names. Fix: write an owed-tick record when such a task lands (a lane log line, or a queued tick), and have it applied, or at least surfaced, once main holds the box. Pin it with a test that the record is written and then cleared by the tick. Withdrawn 2026-12-09: already built - 9538b09ea0 (477 T198): a lane batch ticks nothing (land/ticks.rs lane_untick); the box ticks at promotion onto develop (lane snapshot/promoted.rs), a refused tick one owed line promotion-tick; 477 T24's owed_tick ticks any hand-in on main whose box main holds open; on_main::read passes such work over (477 T203); 484 T24 itself is archived on main
      research: rendering
- [x] T197 a task BUILT INSIDE another (484 T03, 'Built here' in T13's section) is never met as a queue wait on develop: rust/guard/shared/src/builder_queue.rs's develop rule (477 T61) reads the waited task's own done commit, and a built-inside task has none, so 484 T04 and T05 (waits=T03) sat 'waiting on T03' for 9h42m while T13's ac4e4b9106 stood on develop, and make queue lists T03 itself READY; a built-inside task's wait should be met by its host's done commit on develop Withdrawn 2026-12-09: already built - 477 T198 9538b09ea0
      research: rendering
- [ ] T206 make builder-next and builder-brief for repair r385 (477 T202, ejected from check-1924) printed CRATE="docs/generated/make-targets.html named by rust/gate/crates/checks docs/guidance/research/... specs/477-lane-builder-followups/tasks.md" - the repair's crate list is cut from the red's text, so file paths and words reach make builder-checks CRATE=; derive it from the crates holding the failing files
      research: rendering
- [ ] T238 roll-over for specs/*/tasks.md and specs/*/plan.md (moved from 484 T63, outside 484's Scope: no tool roll over outside docs/ and dev/): make task-add and the tick's late split append to both, declared rolls:false in docs/settings/md-rolling.jsonl (lane-345 f416); the appending tools start the next part at the 20,000-byte bar so a baselined file with no finished text left is not refused (484 T56's filing was); about 120 reader and writer files, guards among them; also put this task's id in md-rolling.jsonl rows 7-8 in place of 'for lane-345 f416 (not yet filed)'
      research: rendering
- [ ] T240 a SCHED_OK line in the session's final message sets its named pick aside 'until the pick changes', and nothing lifts it when the reason ends: 477 T193 (set 15:07Z), T197 (16:03Z) and T206 (18:12Z) were each passed over for hours after their briefs could run, until the session found them with make builder-next at ~03:30Z and cleared them by make pool-hold CLEAR=1 - a set-aside should lapse when its stated reason does (a tree frees, the named brief job ends) or after a bound, and make builder-next should list set-asides older than an hour
      research: rendering
- [ ] T241 the land's snapshot-box message (rust/gate/crates/land/src/land/cheap.rs ~465), snapshot_box.rs's doc and a comment at land/ticks.rs:15 still tell the session to tick a task by hand once main holds its box - wrong since 477 T198 (ticks at promotion onto develop, a refused tick writes a promotion-tick owed line); seen by 477 T193
      research: rendering
