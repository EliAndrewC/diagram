# Tasks - feature 481, guards carry process idents; docs/guards.md goes away

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07); `spec.md` (FAITHFUL, round 2, c850deda45); `plan.md`, whose first section (D1 to D9) T01 builds and whose second (D10 to D23) T02, T04 to T10 and T12 to T18 build, and whose third (D24) T11 builds, a `[bugfix]` of T01 the coordinating session filed.

**The order** (spec FR-012, FR-014; plan D9): T01, the split of `docs/guards.md`, is the feature's first build commit and goes before every other task; it is made on 2026-12-07 while the session's record of that date serves, or else after 479 closes. The rest (plan D10, D14, D15, D17 to D22, D24): T02, T04 and T11 after T01, in any order (T03 withdrawn: 477 T110 split `rust/gate/CLAUDE.md`, plan D15); T05 after T04 and T11; T06 after T02, T04, T05 and T11; then T07, T08, T09, T10, T12, T13 and T14 in that order, each after the one before it lands, since they share ident directories (D14); T15 after T14; T16 after T15; T17 after T06; T18 last, after T05 and T14 to T17. A task that writes or checks an ident (T02, T06 to T10, T12 to T18) is built only where 479's ident format and checker stand in its tree (D10).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

