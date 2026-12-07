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
- [ ] T146 lane: a record-gate refusal naming no change of the batch (lane-292, 3 attempts) stops the runner, and every later hand-in starts it again into the same refusal - a hand lane-hold, lane-end and lane-release (ask:lane-292-record-gate) took 13 min; have the runner keep such a batch waiting until record-owed answers what it named, and give make lane an eject of one change (none exists by hand)
      research: rendering
- [ ] T147 the page-session queue's end filing (l7r-gate land --file-pages) stopped on a merge with staging (C8's run-2b44f498: c8-checks.md added both sides, 477 plan.md and tasks.md hunks) and left no retry route - make file-staged there refuses and names the queue's end; the coordinator merged by hand and ran scripts/gates/l7r-gate.sh land --file-pages; give that door a make target and resolve a briefs/*-checks.md stub the session appended to by its side
      research: rendering
- [ ] T148 scripts/sync-with-main.sh's MERGE_ARCHIVE comment (line ~141) still says merge-archive finishes archive paths only; 477 T145 (7c456e0b83) made it take a plan-done.md section's archive marker and keep the other side's new sections
      research: rendering
- [ ] T149 the tier review of batch lane-293: finding f367 (edge, on 7dfa439218, 477 T143; carried, not fixed in place, 468 T165) - `already()` counts a named path as already committed only when `git ls-files` lists it. A path whose deletion the session already committed by hand is not listed, so it still goes to `git add -- <path>`, which fails with "fatal: pathspec '<path>' did not match any files" (rc 128; I reproduced this in a scratch repository). The filing fails, and the reply never says the path is already committed. The old code failed at the same `git add`, so this is not the task's named `HEAD detached` failure, but it is the same situation the task covers (FILES= naming a path already committed) and it still files nothing. Fix: count a path as committed when it is absent from the index, absent from the working tree and changed in HEAD's history (for example, `git log -1 -- <path>` names a commit that deleted it), and say so as for the other committed paths. Pin it with a case beside the `NEW_MD` one in `tests/committed.rs`.
      research: rendering
- [ ] T150 the tier review of batch lane-293: finding f368 (edge, on 06e3253ff2, 477 T144; carried, not fixed in place, 468 T165) - After a pick succeeds, `take_in` returns `$ROOT/$rel` without comparing it to the named file `$f`. The commit it picks is the newest one that ADDED the path (`git log -1 --diff-filter=A`). If the brief was edited on staging or develop after it was added, the session reads the stale first version with no NOTE. That contradicts the commit's own fourth decision ("never a silent swap of content"), and a second start would print the NOTE that the first start did not. Fix: after the pick, run the same `cmp -s "$f" "$ROOT/$rel"` that the already-present branch runs, and on a difference print the NOTE and hand the session `$f`. Alternatively, also pick the later commits on that branch that modify `$rel`. Pin it with a case where the brief is edited in a second commit on staging.
      research: rendering
- [ ] T154 make file-pages (477 T147, Makefile) runs l7r-gate land --file-pages in the pages tree with no check that its page-session queue has ended: the runner keeps no lock or pid (rust/gate/crates/pages/src/runner/work.rs, .git/page-sessions/run-*.log has only ALL DONE at the end), so a hand run under a running session can move its checkout - have the runner record a running queue and the door refuse while one runs
      research: rendering
- [ ] T151 lane: T146's other half, left on the round arbiter's ruling ask:lane-292-record-gate (no tooling fix for one occurrence) - a first-pass row naming no change and no file (lane-292's record gate, runner/run/unowned.rs's stop) leaves the batch open and every later hand-in restarts the runner into the same refusal (lane-292 attempts 1-3, 22:49-23:02, /diagram/.git/l7r-lane/attempts/lane-292-{1,2,3}.log; then 13 min of lane-hold, lane-end, lane-release); keep such a batch waiting until record-owed answers the units its row named - ask the arbiter again with this measured cost first
      research: rendering
- [ ] T152 lane: a make lane-eject repair (why arbiter, 477 T146) names its ruling by the ejected change's own feature (guard shared builder_queue/repairs.rs's ruled reads specs/<that feature>/arbiter.jsonl), but a lane ruling is recorded under the asking feature's (lane-292's under 477, its change 454 T17's) - the brief then names a file with no row line; record the ruling's spec on the eject-asked line or read every specs/*/arbiter.jsonl
      research: rendering
- [ ] T153 lane: lane-292's push-checks row named 454 T17's own files (rust/gate/crates/archive/src/client.rs:25 WHOLE, store.rs:19 POST_BUFFER, check-process-idents) yet the runner read the refusal as naming no change of the batch (/diagram/.git/l7r-lane/attempts/lane-292-1.log, runner/run/unowned.rs) - placed, T17 would have been ejected why refusal with no hand step; find why attribute did not place it (the sync-with-main wrapper, the row cut at its (+1 more line(s)))
      research: rendering
- [ ] T155 builder-brief and builder-next call a make target a NEW mechanism (two builders, KIND=build-half) when it is already built and handed in but not yet on develop: T154 names make file-pages (477 T147, a7b49bd758) and T152 names make lane-eject (477 T146, 2dc7efc7d3), both on staging - say the task waits for that hand-in's promotion instead of sizing it as new
      research: rendering
