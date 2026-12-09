# Tasks - feature 483, the process ident directory's format: one pilot ident for the GM's review, and the summary on each citation

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07, 2026-12-08 and 2026-12-09); `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, judged FAITHFUL with it in the plan's round 1, 25a4d67abd); `plan.md`, its decisions D1 to D10.

**The order** (plan D1; the tooling before the pilot is the coordinating session's instruction of 2026-12-08, under spec FR-011): the tooling first, so the pilot lands passing the checks. T01, both layouts, first; T02, the summary, after T01 (they share `ident.rs`, and the card's check needs T01's layout); T03, the pilot, after T01 and T02; T04, 482's proposal, at any time. The rollout to the other 103 idents is no task here: it waits on the GM's review of the pilot and is a later amendment (spec Scope, FR-001). Amended 2026-12-09 (spec US5, plan D9, D10): T06, the check and the generated references file, then T07, the pilot revised (WAITS T06).

**Each task's kind and its queue line** (`make queue-add F=483 T=<id> KIND=<kind> ...`, written by the session): T01 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES=".claude/agents/process-drift.md .claude/agents/claims-triage.md"`; T02 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES="Makefile" WAITS="T01"`; T03 `KIND=fix FILES="docs/process/COORDINATOR_ONLY_ORCHESTRATES rust/guard/src/guards/coordinator_hooks.rs docs/gm-rulings.md" WAITS="T01 T02"`; T04 `KIND=fix FILES="specs/483-process-ident-format"`.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T06 the check held to the revised new layout (a run under measurements/results/ required, no self_assessment none, the card's first line the summary alone) and an ident's references a generated docs/process/<IDENT>/refs.json, written by make process-refs IDENT= and refused by the check when missing or stale, the pilot's written (plan D2, D5 as amended, D10)
      research: rendering
- [ ] T07 the pilot revised to the GM's review of 2026-12-09: CLAUDE.md, why.md, history.md and measurements/ rewritten to his notes and pilot.md listing each block kept, rewritten or cut, its refs.json regenerated last, then returned to him for another review (plan D9)
      research: rendering
