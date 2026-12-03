# Tasks - feature 475, the layout's follow-ups: feature 463's open tasks not tied to a migration step

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 463's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 463 on 2026-12-01**: 9 boxes, renumbered T01 to T09 in 463's order (463 T76, T83, T84, T85, T106, T109, T110, T111, T124). Each names its 463 id, `(463 T<n>)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 463 box ticked with the pointer `moved to 475 T<n>`. **A bare `T<n>` in a moved line or section means 463's task of that number**; this feature's own tasks are its boxes' ids, `475 T<n>` where the two could be confused. No moved line carries a tag, a `[benefit: ...]` or a `(waits: ...)`. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

