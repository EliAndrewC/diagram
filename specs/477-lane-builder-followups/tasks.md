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
- [ ] T32 [bugfix] the direct route put a red on main: 477 T22 reached origin/main as dd2ebaec16 by the direct route with rust/guard/shared/src/speckit/tasks.rs line 110 uncovered (477 T28's finding), so every batch after it went red in that cover-run (lane-253 landed nothing; T30 now names such a red the base's and holds the lane on one repair). Find which direct route landed it (snapshot/direct.rs's pick, or hand_in/direct.rs's land-tooling) and what its gate ran, and make it run the coverage the lane's gate runs on the crates it changes, so a direct landing cannot leave main red where a batch would have been stopped; pin with a direct landing whose change leaves a line uncovered
      research: rendering
- [ ] T35 [bugfix] the lane stops on a closing it cannot eject: a push-checks closing row naming a feature develop closed (lane-254, 449's 5ddc212fa2) is 'a row naming no change of the batch', so the runner stops (rust/gate/crates/lane/src/runner/run/unowned.rs, attribute.rs); set the closing commit aside or route it as an integrate repair rather than stop - 477 T34 holds such a closing at make file-staged (land/file_staged/held/closing.rs), so only one reaching develop another way meets it
      research: rendering
