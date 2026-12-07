# Tasks - feature 481, guards carry process idents; docs/guards.md goes away

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07); `spec.md` (FAITHFUL, round 2, c850deda45); `plan.md`, whose first section (D1 to D9) its first task builds.

**The order** (spec FR-012, FR-014; plan D9): T01, the split of `docs/guards.md`, is the feature's first build commit and goes before every other task; it is made on 2026-12-07 while the session's record of that date serves, or else after 479 closes. **Owed, not drafted**: T02 onward, with the plan's later sections, are a separate later amendment, by the coordinating session's instruction (2026-12-07).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 the split of docs/guards.md into parts of at most 20,000 bytes under docs/guards/ with a docs/guards/CLAUDE.md index, the file removed, its live pointers and the tools' path lists moved in the same commit - the feature's first build commit (spec FR-014, SC-009, FR-008; plan D1 to D9); its files include rust/guard/src/guards/builder_confine_hooks/background.rs and rust/guard/shared/src/tree/program.rs (HELD)
      research: rendering
