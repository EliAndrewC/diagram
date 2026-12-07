# Tasks - feature 478, the Rust port's remainder: feature 449's open tasks

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); feature 449's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 449 on 2026-12-06**: 3 boxes, renumbered T01 to T03 in 449's order (449 T158, T437, T438). Each names its 449 id, `(449 T<n>)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 449 box ticked with the pointer `moved to 478 T<n>`. **A bare `T<n>` in a moved line or section means 449's task of that number**; this feature's own tasks are its boxes' ids, `478 T<n>` where the two could be confused. Each line's `ask:` ids and the order it states ("lands before the port resumes", "lands with or after that stage's port") are kept as filed. Each task's entry in 449's builders' queue is moved into this feature's `queue.txt` under its new id, with its wait, and removed from 449's; `waits=GM:449#8` (the GM's question 449#8, 449's row).

T02 (449 T437) is the talk the GM asked for before the port resumes, not a build task. Its material is in 449's directory, left there: `specs/449-rust-codebase/port-talk-agenda.md`, which its line names, and `specs/449-rust-codebase/port-talk-gm-goal.md`, the GM's goal for how development runs (his words, 2026-11-26) with the process reviewer's notes, which other features' records point to.

Every task is `research: rendering`. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: the move of three task lines - no map feature, sheet, glyph, placement rule or research page changes in it. T03 (449 T438) draws groves on hamlet maps: its landing writes its own occasion.

## Tasks

- [ ] T01 (449 T158) Phase 4 S13, the deletion close (ask:449-phase4-slices) Q10: tools/claims.py and claims_context, claims_counters, claims_scope, claims_stale, tunables, gates/codeid.py, dead_closure, bundle_door, tools/__init__, l7r/diagram/__init__ deleted (2,443 lines), the claims re-keyed by claims carry, ruff, pyproject's list and the requirements files gone; the phase-4 close; and the Python left with no importer or reader after T222 (found 2026-11-19): l7r/diagram/interactive/, work_counts.py and knobs.json (no reader found), the shapely and scipy dependencies, scripts/gates/codeid.py's split_ids, l7r/diagram/CLAUDE.md's row for a switches.py that does not exist, and the make-only guard's pattern for the deleted hamletgen/__main__.py - each deleted after a measured check that nothing reads it; and `l7r-gate cohort fresh-seed`, whose one outside caller was the deleted make probe (T230, 2026-11-19), deleted if nothing else calls it
      research: rendering
- [ ] T02 (449 T437) lands before the port resumes, NOT a build task: the talk the GM asked for before resuming the port (2026-11-25: 'record those ... not as like a task to definitely be done, but as a set of possibilities to discuss as we talk about the way forward'; 'you could file a task or something where the task is not to do all of this, but rather just to discuss all of this'): discuss every possibility in specs/449-rust-codebase/port-talk-agenda.md (thirteen on 2026-11-25: parallel work and its copies, worktrees against clones, the tooling's own run time, feature size, what must be a spec-kit feature, a builder's context cap against compaction, and an audit register with falsifiers for every optimization), each closed with a Decided: line holding the GM's words, the reasoning and the numbers with 451 T243's task time breakdown in hand, plus the porting process itself and T417; ticked when the GM has discussed them and each is filed, dropped or deferred in his words
      research: rendering
- [ ] T03 (449 T438) the grove at each farm of a row or scattered hamlet, the second half of 449 T417 (split 2026-11-25 at the GM's word: 'if we can work the workable half of T417 overnight then we might as well do that and split the other part off into a separate task'): 0031's drawing page has a row or a scattered settlement draw a grove at each farm and no village belt; T417 removes the wrong belt, this draws the groves, which needs the homesteads stage (parked in rust/parked/src/homesteads/), so it lands with or after that stage's port
      research: rendering
- [ ] T05 449's closing claims, the wording: impl-drift DRIFTED rust/mode_a/src/compound/ground.rs::open_ground#the granary's cart route - the claim says a cart gate, yard and lane but the unit makes a way at least a cart wide from any gate of the court to the granary's door (fix: claim; effect: none) [§20, §23, §24, §37, §46]; and docs/building-programs.md Country shrine's older claim 'bell tower band 6-16 by 6-16 ft - GUESS: searched, the record silent' now backed by 0227 §1032 (the new claim) - reword or drop it (2026-12-07, from 478 T04's citations)
      research: rendering
