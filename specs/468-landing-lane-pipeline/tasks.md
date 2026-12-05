# Tasks - feature 468, the landing, lane and tier pipeline: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 9 boxes, stalls, ejections, conflicts between side-by-side tasks, what each tier catches, renumbered T01 to T09 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 468 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `468 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T201 Tell the running repair builder of a late join (468 T200's rest): a promotion ejection that joins an open repair whose runner builder still runs now rides that builder's owed line (rust/gate/crates/lane/src/dispatch/builder/tier.rs, live_builder) and the joined task waits for a fresh builder after it hands in; restart it on the entry as it now stands as validation's fix-up does (dispatch/builder.rs appended/stop/owe_with) - its pool tree's hold extended to the joined task (task crate builder_brief.rs holder_of refuses a grown bundle today) and the joined change applied into the dirty tree (staged_pick)
      research: rendering
- [ ] T203 validation's re-run after a fix-up is PARTIAL (the GM, 2026-12-05, docs/process-decisions.md 'Validation re-runs only what the fix-up touched'): today the batch's next attempt after its fix-up re-runs the whole gate (land-tier-checks full; runner/run/fixup.rs, the attempt carried again, make land); instead the attempt after the fix-up's commit runs the gate's checks only over what that commit touched - the crates it changes and their reverse dependents (the rust-changed reading), the lint and format of the files it changes, the hook suites its paths select (the hooks-changed reading), spec-lint and the push checks over its delta - and keeps the first attempt's green results for the rest, a red the first attempt showed and the fix-up did not touch still red; main moved meanwhile reruns whole; a land-tier-checks value naming it ('full', 'fixup-partial') so it is one knob; red-first on a batch whose fix-up touches one crate: the re-run runs that crate's checks alone; the time saved measured on the next fix-up batches
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
