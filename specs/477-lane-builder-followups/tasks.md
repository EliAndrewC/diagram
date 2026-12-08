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
- [ ] T152 lane: a make lane-eject repair (why arbiter, 477 T146) names its ruling by the ejected change's own feature (guard shared builder_queue/repairs.rs's ruled reads specs/<that feature>/arbiter.jsonl), but a lane ruling is recorded under the asking feature's (lane-292's under 477, its change 454 T17's) - the brief then names a file with no row line; record the ruling's spec on the eject-asked line or read every specs/*/arbiter.jsonl
      research: rendering
- [ ] T153 lane: lane-292's push-checks row named 454 T17's own files (rust/gate/crates/archive/src/client.rs:25 WHOLE, store.rs:19 POST_BUFFER, check-process-idents) yet the runner read the refusal as naming no change of the batch (/diagram/.git/l7r-lane/attempts/lane-292-1.log, runner/run/unowned.rs) - placed, T17 would have been ejected why refusal with no hand step; find why attribute did not place it (the sync-with-main wrapper, the row cut at its (+1 more line(s)))
      research: rendering
- [ ] T155 builder-brief and builder-next call a make target a NEW mechanism (two builders, KIND=build-half) when it is already built and handed in but not yet on develop: T154 names make file-pages (477 T147, a7b49bd758) and T152 names make lane-eject (477 T146, 2dc7efc7d3), both on staging - say the task waits for that hand-in's promotion instead of sizing it as new
      research: rendering
- [ ] T156 the tier review of batch lane-294: finding f369 (edge, on 2dc7efc7d3, 477 T146; carried, not fixed in place, 468 T165) - `asked()` in `rust/gate/crates/lane/src/end/eject.rs` guards against ejecting the wrong change by matching only the bare task id (`names_batch(&row.to_string(), "T15")`) anywhere in the whole ruling row, including its `asked` text. The real row `ask:lane-292-record-gate` lists all three changes in `asked` ("477 T141 ... 454 T15 ... 454 T17") and says "Do not eject T15" in `what`. So `make lane-eject BATCH=lane-292 C=<T15's commit>` gets past the guard, and it would admit every other change of that batch too. The guard does nothing on the very ruling that motivated it, and the feature is never checked, so a T17 of another feature would also match. Fix: match the feature and task together (`<feature> <task>`, e.g. "454 T17") against the ruling's `what` only, not the whole row. Pin it with the real lane-292 row: T17 accepted, T15 and T141 refused.
      research: rendering
- [ ] T157 the tier review of batch lane-294: finding f370 (edge, on a7b49bd758, 477 T147; carried, not fixed in place, 468 T165) - In `file_staged/pages.rs`, the `ours` rewrite replaces only "then make file-staged again" and its MSG= form. Three other messages that `filing()` can reach from the pages door still send the reader to `make file-staged`, which refuses that tree. That is the dead end T147 was filed to close. The three are in `file_staged.rs`: the lost-swap error in `filed()` ("... unfiled; run make file-staged again"), `held_said` ("... and the next make file-staged files it then") and `under()` ("... - the next make file-staged files it"). Fix: rewrite every `make file-staged` named in a pages-tree reply to `make file-pages`, not two exact phrases. Extend `a_stopped_filing_names_make_file_pages` so no pages-tree reply names `make file-staged`.
      research: rendering
