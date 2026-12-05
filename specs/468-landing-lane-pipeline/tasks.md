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

- [ ] T199 [bugfix] a [blocking] task's direct route carries every change on develop with it, unreviewed: on 2026-12-05 468 T198's hand-in (d681c9d5ed, blocking) landed by the direct route after check-1199 (355e4f9188 'the direct route'), and main took develop's whole tip, so 463 T194 (8f3624d40d, Rust) reached main with no validation gate and no batch review, and lane-208 (3 changes, its gate 2.2 minutes in) was ended as superseded with its review 'owed no more'; hold the direct route to the blocking change alone (the rest left for the next batch), or owe the carried changes a review batch of their own
      research: rendering
- [ ] T200 ONE repair builder for promotion's ejections (the GM, 2026-12-05: 'I actually would like you to make this change now'; docs/process-decisions.md 'One repair builder for promotion's ejected commits'): today each commit promotion ejects is its own repair entry and builder (rust/gate/crates/lane/src/dispatch/builder/tier.rs; snapshot/red.rs); instead, while a promotion repair is open and its builder running, a further ejection (the same snapshot's re-check, or a later snapshot's) JOINS that repair - appended to its units as validation's fix-up takes late units (runner/run/fixup/late.rs), the builder told by the same route - and the builder hands in one commit per ejected task (make builder-done T= with each task, or ALSO=); a repair whose builder already handed in is closed and a new one opens; the duplicate rule (468 T141) stays; red-first on a snapshot ejecting two unrelated commits: one repair entry, one builder, two hand-ins
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
