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
- [ ] T20 [bugfix] eject_revert.rs foreign() attributes a stacked later hand-in's files to the ejected change: lane-251's eject of 476 T56 (2575b63175) stopped on scripts/sync-with-main.sh and tests/hooks/test-sync-with-main.sh, stops() stacked 476 T98's (11627cd556) revert, then foreign() diffed the whole staged stack (git diff --cached --name-only <tip>) against T56's files alone and worded T98's five files (docs/guards.md, land cheap.rs, cheap/tests/push_parity.rs, hand_in/tests/fixup.rs, parity.rs) as 'the revert of 2575b63175 would touch it, a file 2575b63175 never changed'; the repair brief (r295) listed them as in conflict while its tree held only T56's revert with tests/hooks/test-sync-with-main.sh alone unmerged. Fix: name each path against the stacked revert that brings it (or the stop's own unmerged paths) and list in conflict only what the repair tree holds unmerged; pin with a two-revert stack test. Also: a builder whose repair is ALREADY_BUILT cannot make task-add (its tree must carry no change) - give it a route (report CANDIDATES the session files, as 476 T56's did, named in the refusal)
      research: rendering
- [ ] T21 [bugfix] guard-messages' bundle directory /tmp/l7r-check/guard-messages/ is one shared path: a second make guard-messages SUITE=... BUNDLE=1 (another builder's, in parallel) overwrites the first's MANIFEST.md before its message-check reads it (476 T15's builder worked around it by copying each to scratch) - key the bundle directory per tree or per suite and name it in the command's output; pin with two bundles written back to back
      research: rendering
- [ ] T23 the tier review of batch lane-253: finding f316 (edge, on 0ca24b9a91, 477 T20; carried, not fixed in place, 468 T165) - `made()` takes the entry's units (`own`) from the change's first stop via `stack(..., &e.record_red)`, but the repair tree's keep reverts through `eject_revert::one(tree, &tip, change, &[])`, which sets a conflicting record path back to the tip's version instead of stopping on it. A conflicting path in `e.record_red` is therefore listed as in conflict while the repair tree holds it resolved, which is T20's own symptom. Fix: build the units as `one(..., &[])` would, by dropping record paths from the first stop's paths, and pin it with a test where `record_red` names a conflicting record file.
      research: rendering
- [ ] T24 [bugfix] ticks the session made by hand in the 476 shakedown (2026-12-06): work on origin/main whose box stays open until someone runs make tick - 476 T99 (built inside T12's repair 8188bea022, a Built here: line), 476 T56 (repair r295 answered moot, its change 2575b63175 kept on main), 476 T92 (landed by the direct route while its box stood only on staging; owed #178). make builder-next already lists such work 'owed its tick, passed over' (policy.rs, 464 T37) and prints the make tick line. Fix: the lane's runner (or the landing that puts the work on main) ticks each task builder-next would list owed its tick, in the coordinator's tree or on develop as 468 T278's direct route does, with the reason it prints as NOTE; a tick it cannot make says why on an owed line; pin with a built-inside task, a moot repair and a direct landing
      research: rendering
- [ ] T25 make task-add names an open task to fold a small filing into: the GM 2026-12-06 - fold small fixes that share a crate or file group into one task (up to a brief's three jobs) - so when a filing's title names paths (or FILES= is given), task-add lists the open tasks of the same feature whose line or queue entry names the same file or crate, with the one-line way to add the finding to that task's line instead (FOLD_INTO=T<n> appending it under that task as a note, its own box not made); a filing that touches no open task's files is unchanged; never refused, only told (when to require or default to folding is a process-reviewer question, port-talk-gm-goal.md 2026-12-06)
      research: rendering
