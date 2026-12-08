# Tasks - feature 484, docs/ and dev/ cleanup: an inventory first, then one documentation home, an index, and files kept small

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07 and 2026-12-08); `spec.md` (FAITHFUL, 2026-12-08 round 2, 4a7662eb98); `plan.md`, its decisions D1 to D7.

**The order** (spec FR-001, SC-007; plan D4, D6): T01, the inventory, is a measurement; its one-page table is the record of what was done and why, handed to the GM with the result, not a gate (no pool hold, no GM question). T02 builds the size check without arming it and may run any time before T08. Each task waits only on the tasks it depends on: T03 after T01; T04 and T05 after T03; T06 after T05; T07 after T06; T08 last, after T02, T04 and T07. The table may split T03, and T05, into one task per folder group, filed then with `make task-add`; a split task takes its parent's waits, and each task waiting on the parent waits on it too.

**Each task's kind and its queue line** (`make queue-add F=484 T=<id> KIND=<kind> ...`, written by the session): T01 `KIND=measurement MEASURES=1`; T02 `KIND=fix CRATE="rust/gate/crates/checks"`; T03 `KIND=fix WAITS="T01"`; T04 `KIND=fix WAITS="T03"`; T05 `KIND=fix WAITS="T03"`; T06 `KIND=fix WAITS="T05"`; T07 `KIND=fix WAITS="T06"`; T08 `KIND=fix CRATE="rust/gate/crates/checks" WAITS="T02 T04 T07"`.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.
- none: T13 - path text inside comments and an about string only (pool/country-shrines/hoshigaoka-shrine/*.svg, pool/magistracies/{hayakawa,ochiba}-magistracy/*.svg, county-magistracy-example.compound.json); no drawing or placement moved, so no glyph, building or settlement review is owed

## Tasks

- [ ] T03 (fix) the table's moves, merges and deletes, no GM yes waited for: one docs/ tree nested by kind, every reference changed in the same change, each tool run on the new layout, moved.md for 483 (plan D3, D6)
      research: rendering
- [ ] T05 (fix) the oversized .md left in the docs/ tree split within the bar, docs/process-decisions.md among them (plan D3)
      research: rendering
- [ ] T06 (fix) the GM's words: quotes in the docs/ tree replaced by pointers to request.md or docs/gm-rulings.md (spec FR-010)
      research: rendering
- [ ] T07 (fix) the indexes: the root CLAUDE.md's folder list, a CLAUDE.md in docs/ and each kind folder, each within 2,000 bytes (spec US3)
      research: rendering
- [ ] T08 (fix) the size bar armed: the baseline recorded, check md-size in make quick and make static (plan D5)
      research: rendering
- [ ] T14 the tier review of batch lane-307: finding f376 (edge, on 9639e01705, 484 T01; carried, not fixed in place, 468 T165) - table.md marks docs/migration-plan.md DOUBTFUL ("its status table is Python-era ... kept for the GM"). But it sits in a `move` row to docs/guidance/maps/, and T13's line moves "the guidance .md of docs/". The spec's Edge Cases say a doubtful path is "not guessed into an action; it stays where it is, for the GM to rule on". Fix: give docs/migration-plan.md its own `keep` row in place, marked doubtful with its evidence, and leave it out of T13's move.
      research: rendering
- [ ] T16 the tier review of batch lane-307: finding f375 (scope, left open by the fix-up df2f07894b, stops: no; carried, 464 T124) - The commit files T09 in 484's tasks.md and adds a stub section for it to plan.md. T09 is a new `measure` subcommand in rust/gate/crates/measure/ that folds an agent transcript into spent tokens. The spec's Scope puts every folder outside docs/ and dev/ out of 484, except for references to moved paths and the size check's code. Neither the GM's request nor the task line asks for a token-fold tool, and the plan says T01's script is "a measurement, kept with its results, not shipped". The `task/484-T09` branch has no commits past 9639e01705 and T09 is not in queue.txt, so the only thing to undo is the filing. Fix: remove the T09 line and its stub section from 484's tasks.md and plan.md. If the tool is wanted, file it in a tooling feature instead.; the check: The fix-up does what the finding said to do: T09's line is gone from 484's tasks.md, its stub sections are gone from plan.md, nothing else in specs/484-docs-dev-cleanup/ still names T09, and the commit merges cleanly onto staging. But the finding's premise is now out of date, so the scope problem it raised is only half fixed. It said task/484-T09 "has no commits past 9639e01705", so removing the filing would undo everything. That no longer holds. c9cec661a6 ("484 T09: l7r-gate measure spent and make spent TRANSCRIPT=", 00:56, before this fix-up at 01:00) is on that branch and already in staging (2cc801a3be). It adds the `make spent` target in the Makefile, a row in docs/make-targets.html, rust/gate/crates/measure/src/measure/spent.rs with its tests, and the dispatch in measure.rs. Once df2f07894b lands, staging will hold the out-of-scope token-fold tool with no task filed for it, and it will reach main as 484 work. The finding called that work outside 484's spec, and the plan says T01's script is "not shipped". To finish: revert c9cec661a6 out of staging, or, if the tool is wanted, file it in a tooling feature that the GM has approved, whose task owns that commit. Either way, the unfiling should not land on its own and leave the code behind.
      research: rendering
- [ ] T41 docs/guidance/maps/buildings.md line 406 (step 5, the exemplar) still names `review-ledger.md`; repoint to docs/records/review-ledger/ (left by T04: the block is claims-cited, docs/records/claims-section-words.jsonl block ce0d5ffc2669de49, so its edit owes a claims round)
      research: rendering
- [ ] T42 since 484 T32's split of docs/process/process-decisions.md, coverage rows RN-110 to RN-116 (docs/process/coverage.jsonl) still name docs/process/process-decisions.md while their text sits in its parts - the reviews and checks readers cannot find it; repoint each row at the part holding its text (seen by 484 T34)
      research: rendering
- [ ] T44 since 484 T36 the claims bundle reads a split procedure document whole (docs/guidance/maps/buildings.md, building-programs.md and their <stem>/part-N.md), but rust/gate/crates/claims/src/claims/bundle.rs's changed_lines keys the diff by file, so a line changed in a part is not marked in its section as shown (marked.get(&unit.path) finds the head's lines alone); map a part's hunks onto the whole document's lines
      research: rendering
- [ ] T45 the tier review of batch lane-331: finding f401 (edge, on d85b193ce5, 484 T05; carried, not fixed in place, 468 T165) - Splitting the two audit-register entries moved text into `docs/process/audits/<stem>/part-N.md`. `audit_register/measured.rs` reads that directory flat (`read_dir`) in the tree but with `ls-tree -r` at a rev. Measurement units 2026-11-30/lint-cold, 2026-12-01/slot-lane-day and 2026-12-03/472-t15-lane-width are now named only in build-slot/part-1.md, so a push adding a file to one is refused as unnamed while the replay passes it. Fix: read the entries' parts in tree mode as 484 T32 did for process-decisions' parts, with a test.
      research: rendering
- [ ] T46 the tier review of batch lane-331: finding f402 (edge, on d85b193ce5, 484 T05; carried, not fixed in place, 468 T165) - The hand-in completes 484 T05 (no `Leaves open: T05`), though its own message leaves 15 over-bar files to T32-T39. Every tick path reads T05 as done: lane-331's landing will tell the session "T05 still open there, its promotion's tick owed to the session (make tick ...)", and a promotion would tick it outright. Fix: mark T05 left open (on its done line, or by its next split's hand-in) so no route ticks it before its splits land.
      research: rendering
- [ ] T47 the tier review of batch lane-331: finding f403 (edge, on 67a76ecced, 484 T30; carried, not fixed in place, 468 T165) - `docs_audit.rs` section 3 treats every file under `docs/process/audits/` as a register entry, including subfolders. On today's tree `make docs-audit` prints build-slot/part-1.md and measurement-doc-reading/part-1..3.md as "keep	 entry, read by l7r-gate check audit-register" - an empty kind and a false reader, since the register reads its top level only. Fix: section 3 takes files directly under the folder; the parts go to section 7 (named by their head).
      research: rendering
