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
- [ ] T04 (fix) roll-over: dev/review-ledger.md split by month within the bar, every appended .md in docs/ and dev/ rolling over, roll-over tasks filed for the rest (plan D5, D7)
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
- [ ] T23 docs/guidance/maps/usage.md lines 42 and 125 (and migration-plan.md sections 1, 8) still name the deleted Python hamletgen/ as the hamlet generator; the generator is rust/phases/ since 444 (2026-11-07) - found by 484 T13, whose migration-plan update was its status table alone
      research: rendering
- [ ] T24 dead relative links to deleted files, seen by 484 T13: docs/guidance/maps/buildings.md:392,456 (compound_kinds/__init__.py), docs/process/TOOL_CALLS_BATCHED/history.md:15 and docs/process/WHO_MAY_WRITE_WHERE/history.md:22 (../../tests/...), pool/magistracies/{hayakawa,ochiba}-magistracy notes (pack_audit/CLAUDE.md) - repoint or drop each, and have the docs check flag a relative link to a missing file
      research: rendering
- [ ] T25 the deleted Python gate still named as current, seen by 484 T23: docs/guidance/engine/gate.md:29,53,104,204,208 (tests/gate/ seed tests, overlap/registry.py, waterfields/ring_rules.py) and docs/guidance/maps/migration-plan.md section 2 line 88 (the settlement/ package's above-hamlet wings 'covered by tests'); all deleted 2026-11-07 by 444 - repoint each to rust/phases/ (src/driver/check.rs for the finished map's checks) or mark it history
      research: rendering
- [ ] T26 research: 0116's drawing page and buildings.md disagree on Ochiba's east column - questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html §119 puts the guard building (cell and barracks) below the granary, while docs/guidance/maps/buildings.md's Outer court prose and its 'granary below a barracks' claim put the barracks at the head; read pool/magistracies/ochiba's sheet and correct whichever misdescribes it (impl-drift on 484 T13's claims, noted)
      research: rendering
- [ ] T27 claims: two stable decisions in docs/guidance/maps/buildings.md's Outer court section carry no claim - the stable's door at an end into the passage (a gable-entered stable) and no wall between the grooms' room and the passage, drawn as a dashed open edge (a GUESS, 449 T388); write a claim for each and check it (impl-drift UNCLAIMED on 484 T13's claims, outside the change)
      research: rendering
- [ ] T28 one process folder (the GM, 2026-12-08): fold docs/guidance/process/'s 13 files (approach-checklist, container, diff-run, efficiency-tooling, guards/, iteration-loop, measurement, performance-checklist, reviews, spec-kit-and-reviews, switches, work-budget-rubric, worktrees) into docs/process/ beside process-decisions.md and process-idents.md, every reference repointed in the same commit, and docs/guidance/process/ removed
      research: rendering
- [ ] T29 the per-file audit the GM asked for (2026-12-08: 'have we audited each file and directory to see whether it still needs to exist?'): 484 T01 judged the 87 loose files one by one but the folders only as groups (docs/records 1,402 files, docs/process/audits 140, docs/records/measurements 146 units, docs/generated 48, the 34 guidance docs by peek) - give every file and every measurement or session unit its own keep / merge / delete verdict with its evidence (referenced by code or a reviewed doc, written by a tool, last read or cited), act on it as the GM's 2026-12-08 ruling allows (moves and deletes go ahead, he reviews the result), and record each row in the inventory table
      research: rendering
- [ ] T30 promote docs/records/measurements/2026-12-08/484-t01-inventory/t29-audit.sh (484 T29's per-file live-citation audit: every docs/ path judged by code, Makefile, open-task and reviewed-doc citations) to an l7r-gate measure subcommand with a make target, so the next docs audit runs it, not a copy (the hand-in's 461 T211 notice)
      research: rendering
- [ ] T31 docs/records/run-log.md (kept by r377: bypass-log.md links it) names the deleted Python writer scripts/_runstats.py, tests/tooling/test_runstats.py and scripts/check-file-scale.py - repoint at the Rust writer (core/src/logs.rs) and the file-scale check, or say they are gone
      research: rendering
- [ ] T32 T05 split (a): docs/process/process-decisions.md (160,571 bytes) split by its headings within the bar as T05 split the others (a head file naming docs/process/process-decisions/part-N.md), with its reader rust/gate/crates/checks/src/checks/audit_register/measured.rs (DECISIONS, read whole and by git show at a rev) reading the head and its parts; land/carry/overlap.rs's registry path widened to the parts
      research: rendering
- [ ] T33 T05 split (b): docs/process/measurement.md (51,923 bytes, 4 SOURCE markers) split within the bar, its readers rust/gate/crates/checks/src/checks/measurement_doc.rs (DOC, section 6) and process_self_assessment/run.rs (MEASUREMENT_DOC) reading the head and its parts; the SOURCE blocks moved whole (source_block_hooks refuses a write that drops one)
      research: rendering
- [ ] T34 T05 split (c): docs/process/reviewer-notes.md (241,339 bytes, 94 SOURCE markers) and docs/process/coverage-sources.md (35,155, 2) split within the bar, the readers of reviewer-notes' anchors (checks/process_coverage.rs NOTES, reviews/coverage.rs NOTES) and rust/guard/shared/src/coordinator.rs's list of both carried to the parts (a HELD file: make guard-edit); SOURCE blocks moved whole
      research: rendering
- [ ] T35 T05 split (d): the operative docs docs/process/efficiency-tooling.md (50,423 bytes), docs/guidance/maps/usage.md (25,673) and docs/guidance/maps/migration-plan.md (27,123) split within the bar, rust/gate/crates/checks/src/checks/documents/docs_mechanism.rs's OPERATIVE list reading each head's parts so the check still sees their text
      research: rendering
- [ ] T36 T05 split (e): docs/guidance/maps/buildings.md (132,281 bytes) and building-programs.md (115,126, written by make building-programs) split within the bar - the research claims keyed docs/guidance/maps/buildings.md::<section> (claims crate: units.rs, report.rs, commands), gm_attributions.rs's page list, cohort/push.rs and the l7r-mode-a writer carried to the parts; 2 anchor links into building-programs.md repointed
      research: rendering
- [ ] T37 T05 split (f): docs/guidance/research/research-doctrine.md (73,723 bytes) split within the bar, its reader rust/gate/crates/checks/src/checks/documents/citation_inventory.rs (DOC) reading the head and its parts
      research: rendering
- [ ] T38 T05 split (g): docs/records/history-rewrite-301.md (600,782 bytes, no headings) split by commit-id prefix as table.md row 28 says, its readers (rust/gate/crates/land/src/land/parity.rs message, scripts/sync-with-main.sh:256) naming the folder; and docs/records/timings.md (31,687) split by its headings unless T04 rolls it
      research: rendering
- [ ] T39 T05 split (h): the two left files holding SOURCE: GM NOTES blocks, docs/gm-rulings.md (21,119 bytes, 4 markers; parked.rs names its section) and docs/records/session-records/c6fd72d1/gm-attributions-audit.md (109,904, 1), split within the bar with every SOURCE block moved whole - source_block_hooks refuses a write that drops one, so the split goes by its escape or a mv the guard allows, not around it
      research: rendering
- [ ] T40 the review ledger's union merges can leave a month part past 20,000 bytes: two sides appending to the same last part of docs/records/review-ledger/ (484 T04) each within the bar merge by row (land carry/ledger.rs merged, the --merge-union driver of scripts/sync-with-main.sh, scripts/take-tip.sh) into one part over it; the next append rolls over, but check md-size (rolling true) refuses the merged part once 484 T08 arms it - move a merge's overflow rows to the next part, or let the series' last part through
      research: rendering
- [ ] T41 docs/guidance/maps/buildings.md line 406 (step 5, the exemplar) still names `review-ledger.md`; repoint to docs/records/review-ledger/ (left by T04: the block is claims-cited, docs/records/claims-section-words.jsonl block ce0d5ffc2669de49, so its edit owes a claims round)
      research: rendering
