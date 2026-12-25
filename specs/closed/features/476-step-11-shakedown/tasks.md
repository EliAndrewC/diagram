# Tasks - feature 476, step 11, the shakedown: feature 463's step 11 as its own feature

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); `spec.md`; `plan.md`.

**Moved from 463 on 2026-12-06**: 2 boxes, 463 T034 and T94, renumbered by `make task-add`. Each names its 463 id, `(463 T<n>)`, first after its own id; its 463 box closed with the pointer `moved to 476 T<n>`. **A bare `T<n>` or "plan.md Step <n>" in a moved line means 463's**, but a `(waits: ...)` clause, which names this feature's; this feature's own tasks are its boxes' ids, `476 T<n>` where the two could be confused. T034's `(waits: T193 lands)` is dropped: 463 T193 is ticked. **The start of the run waits on the GM's go**, question 463#1: the first box's line in `queue.txt` holds it (`waits=GM:463#1`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

**Shakedown run start (the measures' zero)**: 2026-12-06T16:17:52Z - the GM's go 463#1 (2026-12-06), started once 477 T02 and T05-T10 were on origin/main (lane-243 landed T08, T10); the measures are taken from this time (docs/process-decisions.md, "How a shakedown run is measured").

- [x] GM review (make gm-reviewed F=476) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
