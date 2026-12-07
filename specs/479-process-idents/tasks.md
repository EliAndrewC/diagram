# Tasks - feature 479, process idents: stable, citable process decisions, and a coverage ledger for the process reviewer's notes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06 and 2026-12-07, and amendments 1 and 2); `spec.md` (FAITHFUL, round 3); `plan.md`, whose decisions D1 to D27 and task sections these tasks build.

**The order** (spec FR-017, SC-010; plan D24): T01 moves the notes and T16 fixes the source-block guard, then phase 1 (T02 to T04), then phase 2 (T05 to T11, and T15), then phase 3 (T12), which waits on phase 2's checker (T05, T06) alone (SC-010), and the calibration ident (T13). Each task's queue line carries its `waits=` from plan D24. T14 is DEFERRED (FR-029): open, never queued, not built in this feature; its hold from the pool (`make pool-hold`, plan D25) is the session's, owed.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T03 phase 1: l7r-gate check process-coverage - every GM block of the notes closed and with an id, every section holding no block with an id after its heading, a split passage's child rows checked, every id one ledger row with a valid status, and the per-item ratchet against the merge base (an item back to UNCOVERED only with a recorded return, a COVERED or DECLINED passage split into an UNCOVERED child only on its recorded PARTIAL ruling or that child's return, returns counted apart), run in make quick, the push's table and make file-staged for a filing of the notes or the ledger - after T02 (plan D5, D6)
      research: rendering
- [ ] T04 phase 1: the adversarial coverage check, run as a wave - the coverage-check agent (CAPTURED, PARTIAL or MISSED per COVERED item), make coverage-bundle with each item's original words (a passage's block and the session's text with it) beside its idents' directories, and make coverage-checked recording rulings, each with a CR- id, in dev/process/coverage-rulings.jsonl, a PARTIAL naming the distinct concerns a passage is split on; informal, no gate reads it - after T02 (plan D7)
      research: rendering
- [ ] T05 phase 2: the process-ident convention in docs/process-idents.md (ident format, citation per file kind, dev/process/<IDENT>/ files, labels, triggers, enforcement and self-assessment declarations), l7r-gate check process-idents over the directories and every PROCESS: citation, and make process-owed for due triggers and a retired ident's citers - after T03 (plan D8 to D12, D16)
      research: rendering
- [ ] T06 phase 2: a setting added or changed - a const or static in rust/gate or rust/guard whose initializer holds a numeric literal (Duration included), or a NAME = <number> knob or a ${NAME:-<number>} default in the Makefile or scripts - carries PROCESS: <IDENT>, GUESS or NONE, the 634 standing ones (609 Rust, 2 Makefile knobs, 5 script knobs, 18 defaults, plan D13's commands at d7ec4fd401) in dev/process-citation-baseline.jsonl which only shrinks, and an ident.json value checked against the setting it names - after T05 (plan D13, D14)
      research: rendering
- [ ] T07 phase 2: the root CLAUDE.md rule that new tooling cites its process idents, a checklist carries the ident of the process it encapsulates and a new process reviewer note is written in dev/process/reviewer-notes.md alone (pointing at docs/process-idents.md), and check process-idents failing an untagged new checklist, the standing ones baselined - after T05 (plan D15)
      research: rendering
- [ ] T08 phase 2: the self-assessment checklist as the reviewer's answer form (each item's evidence requirement and origin, the open question last) and make self-assessment-check failing an item with no verdict, a MET with no evidence or an N/A with no why, origin-less items listed as pruning candidates - after T05 (plan D19)
      research: rendering
- [ ] T09 phase 2: a self-assessment run's record under dev/process/<IDENT>/assessments/<date>/ - make self-assessment-start, the measurer's bundle with no expected value and the assessor's refused until author.md is committed and never holding it, and make self-assessment-close writing each author-assessor difference as a finding and holding the close on a NEEDS-MEASUREMENT - after T08 (plan D20)
      research: rendering
- [ ] T10 phase 2: the process-measurer (Sonnet) and process-assessor (Opus) agents, their tiers pinned, and make self-assessment-dispute sending an author-assessor dispute past 2 rounds (GUESS) to the round arbiter through make arbiter-ask, its ruling recorded - after T09 (plan D18, D21)
      research: rendering
- [ ] T11 phase 2: an ident's adversarial reviewer criteria kept in dev/process/<IDENT>/criteria.md and carried into the lane's tier review bundle for each ident a reviewed change cites, a reviewer entry naming a criterion criteria.md lacks failing check process-idents - after T05 (plan D17)
      research: rendering
- [ ] T12 phase 3: the three meta-decisions as the first idents - dev/process/CONCERN_FITS_EXISTING_IDENT, CONCERN_NEEDS_OWN_IDENT and IDENT_SPLIT_WHEN_OVERGROWN, each UNMEASURED with no procedure yet, its trigger the first case that arises, its enforcement and self-assessment none: no procedure yet - after T05 and T06 (plan D23)
      research: rendering
- [ ] T13 dev/process/REVIEWER_CALIBRATION, one ident for every reviewer (too harsh: overturned or wording-only fixes; too lenient: high pass rate with later regression marks), make reviewer-calibration measuring it from the review ledger, the arbiter's rulings and [regresses:] marks, its first measurement recorded - after T12 and T09 (plan D22)
      research: rendering
- [ ] T14 DEFERRED, not to be built in this feature: the seeded-flaw calibration test (an assessment given a known seeded flaw now and then, to test a reviewer's calibration) - kept open so it is not forgotten, the GM 2026-12-07; never queued, to be held with make pool-hold, its ledger item filed by T02 (FR-029, plan D25)
      research: rendering
- [ ] T15 phase 2: process claims through the claims machinery - a PROCESS: citation owed a check when its unit or its ident's decision.md or ident.json moves, its own index dev/process/claims-index.json, claims-triage reused on a changed decision.md, a process-drift agent of impl-drift's shape judging each owed claim, findings report-only - after T06 (plan D14)
      research: rendering
- [ ] T17 the coordinator guard's kept-file wording names dev/process/coverage.jsonl: since 479 T02 the session may write it (rust/guard/shared/src/coordinator.rs kept), but coordinator_hooks.rs's header (line 34) and its refusal message (line 442, a guard message owing make guard-messages) and docs/guards.md's coordinator row still list the reviewer notes and the review ledger alone, so a refused session is not told the ledger is its to write (rust/guard/src/guards/coordinator_hooks.rs, HELD; docs/guards.md)
      research: rendering
- [ ] T18 dev/process/coverage-rulings.jsonl (479 T04's record, written by make coverage-checked in the coordinator's tree) is not among the kept files in rust/guard/shared/src/coordinator.rs, so filing it is not spec-only (land/fast_track.rs spec_only) and make file-staged needs FILES=; add it to the coordinator's kept files beside coverage.jsonl and reviewer-notes.md (a guard change; its test is the_five_kept_files_and_nothing_beside_them) - found by 479 T04's build half, 2026-12-07
      research: rendering
- [ ] T19 the tier review of batch lane-259: finding f330 (edge, on 180af7bd54, 479 T16; carried, not fixed in place, 468 T165) - An opening with no closing anywhere after it still reads as no block, and `the_blocks_read` pins that (`blocks("ours\n{OPEN}\n> never closed\n")` is empty). The GM's words in a trailing unclosed block can therefore be edited with no escape. The task line asks for "an unclosed block read as its opening and the quoted lines after it, an Edit anchored in those still refused", without limiting it to one met by a later opening. It has happened: at b6fe1233e6 (2026-12-02 07:28 -05:00) the forty-ninth message's block was the file's last opening, with no END after it. At 7905515d67 (07:52 -05:00) the fiftieth's was. Fix: in `blocks()`, read an opening with no closing after it as `quoted(disk, start)`, the same as one met by a later opening, and change the test pin to expect `"{OPEN}\n> never closed"`.
      research: rendering
- [ ] T20 rust/gate/crates/reviews/src/reviews/coverage.rs lines 18-19 (479 T04, d9bfea2f89) still say dev/process/coverage-rulings.jsonl is no kept file of l7r_shared::coordinator and is filed with make file-staged FILES=; since 479 T18 (5fe69722fb) it is kept and its filing is spec-only - reword the header (found by 479 T18, 2026-12-07)
      research: rendering
- [ ] T21 the tier review of batch lane-260: finding f331 (edge, on 10444ad9ec, 479 T03; carried, not fixed in place, 468 T165) - `process_coverage::judge` returns "nothing to check" whenever neither the notes nor the ledger exists, before the ratchet runs, even when the base ledger has rows; deleting both files therefore passes `make quick`, the push and `make file-staged`, against plan D6's "a row removed fails". Fix: return early only when `base` is also `None`; otherwise run `ratchet::judge` against no rows, so every base row is reported gone.
      research: rendering
- [ ] T22 the settings rule (check process-idents, rust/gate/crates/checks/src/checks/process_idents/settings.rs) reads no const or static inside a function body: 9 such numeric items at bb2340b8be (e.g. STEP in rust/guard/src/guards/agent_stall_hooks.rs, TAIL in stall_watchdog_hooks/pass.rs, SEQ in guard/shared/src/tempdir.rs) owe no marker; the session's ruling (2026-12-07, the literal reading of D13's 'a const or static in rust/gate or rust/guard'): a const inside a function body is a const, so read them too (claims' rust_items does not enter fn bodies) and seed them into the baseline
      research: rendering
- [ ] T23 phase 2: check process-idents refuses an ident whose ident.json self_assessment declares a checklist (kind checklist) with no self-assessment.md in its directory - plan D10's 'where a checklist is declared'; T05's ident.rs and T08's form check read the file only where it exists (rust/gate/crates/checks/src/checks/process_idents/ident.rs) - after T08
      research: rendering
- [ ] T24 process_coverage/tests.rs:438, 479 T21's test deleting_the_notes_and_the_ledger_with_rows_at_the_base_reports_every_row_gone: its exists closure (absent) is never called, so make crate-checks CRATE=rust/gate/crates/checks fails cover on that line (found by T11's coverage run, 2026-12-07)
      research: rendering
