# Tasks - feature 479, process idents: stable, citable process decisions, and a coverage ledger for the process reviewer's notes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06 and 2026-12-07, and amendments 1 to 4); `spec.md` (FAITHFUL, round 3, and amendments since); `plan.md`, whose decisions D1 to D31 and task sections these tasks build.

**The order** (spec FR-017, SC-010; plan D24): T01 moves the notes and T16 fixes the source-block guard, then phase 1 (T02 to T04), then phase 2 (T05 to T11, and T15), then phase 3 (T12), which waits on phase 2's checker (T05, T06) alone (SC-010), and the calibration ident (T13). Each task's queue line carries its `waits=` from plan D24. T14, the seeded-flaw calibration test, is built in this feature after T09 and T10 (FR-029, the GM's amendment 3) and run by hand, on no schedule (plan D25); its queue line is the session's to add. Amendment 4's tasks (spec FR-038, plan D28 to D31) belong to no phase: T32, the measurement document, waits on nothing; T33 on T32; T34 on T32 and T33; T35 on T32, T09 and T10; their queue lines are the session's to add.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T39 REVIEWER_CALIBRATION's landings trigger is owed (make process-owed: 159 tasks landed on origin/main since 2026-12-07 against its trigger of 100): run make reviewer-calibration again and add its line to dev/process/REVIEWER_CALIBRATION/measurements.jsonl, as decision.md's 'Its trigger' says
      research: rendering
- [ ] T40 A landings trigger's re-measure cannot clear it on the day of its since: owed.rs's landed_since counts each origin/main tick commit by its own day (%cs >= since), so REVIEWER_CALIBRATION measured again on 2026-12-07 (479 T39) had to move since to 2026-12-08, leaving later 2026-12-07 landings in neither period; count from the ident's last measurements.jsonl line's base commit (git log <base>..origin/main) where it has one, exact to the landing (rust/gate/crates/checks/src/checks/process_idents/owed.rs; record dev/measurements/2026-12-07/479-t39-reviewer-calibration/record.md)
      research: rendering
