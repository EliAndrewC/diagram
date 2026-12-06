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
- [ ] T08 the GM review box of a feature with no unreviewed gm-review.jsonl row stays unticked in tasks.md though the state rule reads it closed since 477 T04 (rust/guard/shared/src/speckit.rs state_parts): have the last task's tick (rust/gate/crates/task/src/tick) tick it, after the close check as make gm-reviewed does (rust/gate/crates/reviews/src/reviews/gm_review.rs), so tasks.md agrees with the state; 385, 413, 431, 450, 453 carry such a box today
      research: rendering
- [ ] T10 [bugfix] feature_approval_hooks::at_rev reads a GM-box feature that owes its close check as closed (it cannot run the implementation check at a revision), while make speckit-todo reads it in progress since 477 T07 (8491095026): a task added to 385 or 413 is refused as reopening a closed feature (rust/guard/shared/src/guards/feature_approval_hooks.rs:270); the guard and the gate agree on one state - from 477 T07's report
      research: rendering
