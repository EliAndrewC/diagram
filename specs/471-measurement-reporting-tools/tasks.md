# Tasks - feature 471, the measurement and reporting tools: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 15 boxes, task-time, task-progress, sampler-report and their accounting, renumbered T01 to T15 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 471 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `471 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T25 make events-refile still leaves 504 lines after 471 T23's repair and bare-id rules (2026-12-03, DRY=1 on /diagram/.git/l7r-events): T144 231 in _unassigned (briefs 'Carry out the T144 ledger ruling', 'Arbiter: T144 land ledger refusal' - 8 features have a T144, so no bare id places them), 475's log 111 (T48, T24, T79: bare ids of 11-39 features, some briefs naming another number after 451 T56's writer, which 471 T24 leaves), and 53 lines booked to the taking of main's repair ids r104, r106, r145, r170 whose entries name no feature (land/take_main.rs files feature empty) - a rule giving the taking of main's repairs an owner (464?) or a make task-time line counting them unplaced (rust/gate/crates/measure/src/measure/event_log/refile.rs, refile/by_repair.rs)
      research: rendering
- [ ] T26 make events-refile still leaves 86 lines after 471 T25 (2026-12-03, DRY=1 on /diagram/.git/l7r-events): 475's log 30 (message-check T129/T23/T33 briefs whose prompts name a scratch file, no feature; T79 8 of 463 plan-amendment drafts), 464 T63 14, 474 T026 14 (a three-digit id no feature has), 461 T591/T601/T611 - each needs its source read before a rule (rust/gate/crates/measure/src/measure/event_log/refile.rs, refile/by_bare.rs)
      research: rendering
