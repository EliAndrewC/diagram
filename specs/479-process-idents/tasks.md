# Tasks - feature 479, process idents: stable, citable process decisions, and a coverage ledger for the process reviewer's notes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06 and 2026-12-07, and amendments 1 to 4); `spec.md` (FAITHFUL, round 3, and amendments since); `plan.md`, whose decisions D1 to D31 and task sections these tasks build.

**The order** (spec FR-017, SC-010; plan D24): T01 moves the notes and T16 fixes the source-block guard, then phase 1 (T02 to T04), then phase 2 (T05 to T11, and T15), then phase 3 (T12), which waits on phase 2's checker (T05, T06) alone (SC-010), and the calibration ident (T13). Each task's queue line carries its `waits=` from plan D24. T14, the seeded-flaw calibration test, is built in this feature after T09 and T10 (FR-029, the GM's amendment 3) and run by hand, on no schedule (plan D25); its queue line is the session's to add. Amendment 4's tasks (spec FR-038, plan D28 to D31) belong to no phase: T32, the measurement document, waits on nothing; T33 on T32; T34 on T32 and T33; T35 on T32, T09 and T10; their queue lines are the session's to add.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T09 phase 2: a self-assessment run's record under dev/process/<IDENT>/assessments/<date>/ - make self-assessment-start, the measurer's bundle with no expected value and the assessor's refused until author.md is committed and never holding it, and make self-assessment-close writing each author-assessor difference as a finding and holding the close on a NEEDS-MEASUREMENT - after T08 (plan D20)
      research: rendering
- [ ] T21 the tier review of batch lane-260: finding f331 (edge, on 10444ad9ec, 479 T03; carried, not fixed in place, 468 T165) - `process_coverage::judge` returns "nothing to check" whenever neither the notes nor the ledger exists, before the ratchet runs, even when the base ledger has rows; deleting both files therefore passes `make quick`, the push and `make file-staged`, against plan D6's "a row removed fails". Fix: return early only when `base` is also `None`; otherwise run `ratchet::judge` against no rows, so every base row is reported gone.
      research: rendering
- [ ] T29 round arbiter's ruling records whether the reviewer was upheld or overruled: an accept closes a unit either way and no arbiter.jsonl field tells them apart (7 of 8 modal accepts read 2026-12-07 upheld the reviewer, garden-pond's modal-form overturned in prose alone), so make reviewer-calibration (rust/gate/crates/reviews/src/reviews/calibration.rs) cannot read FR-028's overturn measure; add a field to .claude/agents/round-arbiter.md's ruling form and make arbiter-ruled, then count it
      research: rendering
- [ ] T32 docs/measurement.md, the one measurement document (amendment 4; the shape the GM approved 2026-12-07, 'sounds good, please do that'): its Load this file when line, nine sections (why we measure, the units, minutes versus blocking minutes with the GM's ruling verbatim, categories, how the data is captured, the reports one line each, what they are used for, known limits, porting to merge requests) and the reference-implementation table (concept, module path, the test that pins it) (plan D28)
      research: rendering
- [ ] T33 l7r-gate check measurement-doc: every measurement make target (its recipe runs the gate's measure subcommand or a script under scripts/measure/, or one of the six report subcommands the check names: review-cost, review-census, reviewer-calibration, agent-census, budget-sheets, test-times) and every module directly under rust/gate/crates/measure/src/measure/ named in docs/measurement.md, and every other Makefile target recorded with its reason in dev/measurement-ruled-out.jsonl (240 seeded), a test pinning a missing target of each rule (make review-census among them), a missing module and a new target neither placed nor ruled out failing - after T32 (plan D29)
      research: rendering
- [ ] T34 the measurement document's facts checked by a reader that did not write it: a measure-reader (Sonnet) dispatch per section reads each factual claim of docs/measurement.md against the code, HOLDS, WRONG or CANNOT-TELL with file and line, recorded in dev/audits/measurement-doc.md; each WRONG fixed in the document and read again before the tick - after T32 and T33 (plan D31)
      research: rendering
- [ ] T35 pointers to docs/measurement.md: the root CLAUDE.md Key paths index, docs/process-idents.md (MEASURED and a self-assessment run), make self-assessment-bundle's measurer and assessor bundles carrying its path, and the process-measurer and process-assessor agents naming it as how a figure was measured; and the coverage ledger's row for amendment 4's third message (FR-036) - after T32, T09 and T10 (plan D30)
      research: rendering
- [ ] T36 the tier review of batch lane-263: finding f341 (edge, on 8cc2eeee3b, 479 T14; carried, not fixed in place, 468 T165) - A seeded run is told apart only by its key in this clone's git common directory, which no commit carries. Once the seeded run is committed and reaches another clone (or the common directory is rebuilt), `run_of` and `close` there read it as an ordinary run. A `make self-assessment-close IDENT= DATE=<seeded run>` there would write `findings.jsonl` about the decision from a planted figure. Before its close, nothing in the repository marks that run as seeded. Fix: have the close (and the bundle) refuse a run whose date sorts before an existing run's and that has no `bundled.json` history from its own `self-assessment-start`, or record seeded run paths, without the item, in a committed file the assessor's bundle never copies.
      research: rendering
- [ ] T37 [bugfix] make lint-fix (clippy doc_markdown) wraps a doc-line PROCESS citation's ident in backticks, and check process-idents then reads the line as citing nothing, so the setting turns uncited (rust/gate/crates/checks/src/checks/process_self_assessment calibration.rs, lane-263 fix-up r319 6a3a12f1dc, fixed there by hand): the citation reader must accept a backticked ident, red-first with a backticked doc-line case
      research: rendering
