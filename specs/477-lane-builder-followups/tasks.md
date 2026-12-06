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
- [ ] T14 the tier review of batch lane-243: finding f309 (edge, on 2e84223100, 477 T10; carried, not fixed in place, 468 T165) - In `owes_close` (rust/guard/shared/src/guards/feature_approval_hooks.rs), a launcher that never answers counts as "owes", so the feature reads open. That covers a timeout at the 20 s limit, a failed run, or a stale gate binary rebuilding inside the push's hook; the launcher builds when its sources are newer. So when a feature passes its close check, has only its GM box open and has no rows (431, 450 and 453 today), `reopened()` reads the push's base as open and lets a task added to the closed feature through without the GM's approval line. That is the opposite of the "failing toward the guard" the decision list claims, and in that case the guard disagrees with `make speckit-todo`, which would have read the feature closed. Fix: only an answered non-empty list (or a raise reported by the close check itself) should read open. A launcher that timed out or did not answer should read the arm as 477 T04 did (closed), and the refusal should say the close check could not be asked. Test it with a stand-in launcher that sleeps past the limit or exits without output.
      research: rendering
