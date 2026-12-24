# Tasks - feature 524, 523's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t02-to-t16.md`
- `tasks/02-t18-to-t20.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T23 [kind: docs/tooling] docs/process/performance-checklist.md lines 17-18 say the call-count tripwire (feature 427) catches work creeping back, with make perf-fanout and make phase-calls: all three went with the Python engine (444 T39, 449 T223). Name make work-budget-review, which refuses a push past a stage's accepted count, in their place, and cite TIME_THE_GOAL_COUNT_THE_GATE's rules at that section (lines 12-18) and at l7r/diagram/CLAUDE.md lines 103-112, which state them uncited (found by 523 T18)
      research: rendering
- [ ] T24 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T18, the conversion of `PERF_CALL_COUNTS_GATED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T21 [kind: local/tooling] The deleted perf bookends are still said to be taken: the Makefile's line 134 ends make done with 'FULL - plus the perf bookends' and 'FULL=1 adds only the perf bookends', its comment at line 29 calls the pair a flag at landing, and docs/process/efficiency-tooling/part-3.md line 17 and part-4.md line 46 say the same, though make perf-gate went with the Python engine (444 T39, 449 T218); each says what FULL=1 does now, or is cut (found by 523 T16, converting PERF_BOOKENDS_REQUIRED)
      research: rendering
- [ ] T25 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T16, the conversion of `PERF_BOOKENDS_REQUIRED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T26 [kind: docs/tooling] two rules with no owning process decision, found by 523 T78 converting PLAN_READ_BY_SECTION: the 20,000-byte md-size bar (rust/gate/crates/checks/src/checks/md_size.rs CAP, docs/settings/md-rolling.jsonl) and the roll-over of a feature's open files into parts at that bar (rust/guard/shared/records/src/features/archive/{series,plan_parts,tasks_parts,request,backfill_parts}.rs; 477 T238, T294, T330, 487 T08) - place each by docs/process/placement-checklist.md and cite its sites
      research: rendering
- [ ] T27 [kind: local/tooling] an archive part grows past the 20,000-byte bound when a hand-in merges a section another branch archived into it (PLAN_READ_BY_SECTION.records_cut; found by 523 T78): specs/502-lane-builder-followups-9/archive/plan-done/001-T03-T34.md was cut at 19,196 bytes (af9985c4c9) and stood at 24,890 after 502 T21's hand-in (79cf9052ec, 2026-12-22); the likely writer is rust/gate/crates/land_carry/src/carry/sections/archived.rs, which puts a carried section into its existing part and never cuts the part again
      research: rendering
- [ ] T29 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T79, the conversion of `POOL_TREE_PREWARMED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T30 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T82, the conversion of `PORT_DEFERRED_REVIEWS_RECORDED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T34 [kind: local/tooling] the cap on a Rust function's length (100 lines; the GM 2026-10-10, feature 370) is held by no process decision: rust/gate/crates/rustc/src/rustc/fn_length.rs, the workspace's lint table and docs/guidance/engine/rust-code.md (Functions) carry it, while PYTHON_FUNCTION_STATEMENT_CAP, its Python form, is retired; place it by docs/process/placement-checklist.md and cite its sites
      research: rendering
- [ ] T35 [kind: local/tooling] the duplicate-defs and function-cap arms of reads() in rust/gate/crates/tree/src/checks.rs (lines 116-131) read Python that is gone and only the crate's own tests ask for them (checks/tests.rs, 7 places): take both arms out and move those tests to a live check's name
      research: rendering
- [ ] T37 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T84, the conversion of `PYTHON_FUNCTION_STATEMENT_CAP`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T36 [kind: docs/tooling] three docs state the deleted Python checks as run now: docs/process/iteration-loop/part-2.md line 29 (the type check in quick is one-shot pyrefly), docs/process/efficiency-tooling/part-3.md line 76 and part-4.md line 68 (ruff, ruff format, pyrefly, the coverage floor); all went with 449 T78 (ad8097a50b): say what holds for Rust or mark them history
      research: rendering
- [ ] T38 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T85, the conversion of `PYTHON_TYPECHECK_ONE_SHOT`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T32 [bugfix] [kind: local/tooling] make page-check stamps the page area and runs nothing: an asset edit under l7r/diagram/interactive/assets/ passes the push on it although no test has read the asset (Makefile page-check; 449 T78 deleted its Python tests under 449 FR-001b, the recipe kept its two stamp writes); decide between running the page's Rust tests (rust/mode_a/src/page/, the kinds and about tests) before the stamp, and dropping the area; the page area's classes/*.py pattern in rust/gate/crates/tree/src/stamp.rs matches no tracked file
      research: rendering
- [ ] T33 [bugfix] [kind: local/tooling] the browser stamp area has no reader: make done and make page-check write gate-green-browser and no command asks stamp --fresh browser (its reader, make test's skip of the browser tests, went with the Python tests, 449 T78), so the area, its Chromium salt and the undefined BROWSER_SKIP in the Makefile's done recipe do nothing (rust/gate/crates/tree/src/stamp.rs); delete them or give the skip its reader back
      research: rendering
- [ ] T39 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T83, the conversion of `PUSH_NEEDS_GREEN_GATE`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T41 [kind: local/tooling] PLAN_READ_BY_SECTION: the code disagrees with the decision's text, which stands (process-drift in 523 T78's close-out): rust/guard/shared/records/src/features/archive.rs::cut#PLAN_READ_BY_SECTION - Some(run) if run.0.contains(&lead) joins a piece only to the run just before it, so a task shorter than a part whose sections stand apart (a bundle's member with a later section of its own) can be divided among parts, where records_cut says a task is divided only where it is longer than a part and why.md itself names this a fault of the code; decided: cut, whole task by whole task, into parts of a bounded size; fix: code; effect: a reader or tool wanting one such task opens several parts instead of one, though the index names them all and no text is lost
      research: rendering
- [ ] T45 [kind: local/tooling] [procedure: process-decision-conversion] conversion 81 of the rollout: `RESEARCH_CLAIMS_CHECKED` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T46 [kind: local/tooling] [procedure: process-decision-conversion] conversion 82 of the rollout: `RESEARCH_POINTER_NAMES_FRAGMENT` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T40 [detection] [bugfix] [kind: local/tooling] make record-checked FIXED_BY= takes a finding of quote-check's own as another check's: run_fixed (rust/gate/crates/owed/src/record/owed/answers/cli.rs) reads no check name from it, so a quote-check fix is settled with no confirming pass, against QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared (399 FR-001: another check's finding); 3 of the 5 declared answers now in .git/record-checks name quote-check (0451, measured 2026-12-24 by 523 T86); refuse a FIXED_BY that opens with quote-check or names no record check, with its test
      research: rendering
- [ ] T42 [detection] [bugfix] [kind: local/tooling] A footnote whose link moved to another URL under the same source key settles its quote-check unread: units::quotation_key (rust/gate/crates/core/src/record/units.rs) hashes the cited keys, the quoted passages and the claim sentences, never the note's href, where QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim holds the link too (399 spec, What it is 1; READABLE is judged on the page linked); add the note's links to the key, the qkeys kept before it still read, with its test (found 2026-12-24 by 523 T86, reading the code)
      research: rendering
- [ ] T47 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T86, the conversion of `QUOTE_CHECK_SETTLED_BY_OTHER_FIX`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T48 [kind: local/tooling] [procedure: process-decision-conversion] conversion 83 of the rollout: `RESEARCH_WAITS_ON_SWITCH` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T49 [kind: local/tooling] [procedure: process-decision-conversion] conversion 84 of the rollout: `REVIEWED_TREE_FROZEN` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T50 [kind: local/tooling] [procedure: process-decision-conversion] conversion 85 of the rollout: `REVIEW_ONE_UNIT_PER_DISPATCH` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T51 [kind: local/tooling] [procedure: process-decision-conversion] conversion 86 of the rollout: `REVIEW_ON_GREEN_GATE` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T53 [kind: local/tooling] [procedure: process-decision-conversion] conversion 87 of the rollout: `SESSION_SET_DOWN_CHECKED` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T43 [detection] [bugfix] [kind: local/tooling] README_WRITTEN_BY_GM.readme_refused let through by its guard in two forms: a README removed, renamed or put in place by git (git rm docs/README.md, git mv a.md docs/README.md, git mv docs/README.md b.md) and a NotebookEdit of README.ipynb, whose path stands in notebook_path while the guard reads file_path - each let through by the built guard, observed 2026-12-24, method: the calls sent through tests/hooks/readme-hooks.sh with CLONE_MAIN=/repo; rust/guard/command_rules/src/guards/readme_hooks.rs, hit and written; the decision's why.md names the limit, to be cut with the fix
      research: rendering
- [ ] T54 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T87, the conversion of `README_WRITTEN_BY_GM`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T56 [kind: local/tooling] [procedure: process-decision-conversion] conversion 88 of the rollout: `SESSION_WRITES_IN_OWN_TREE` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T44 [detection] [kind: local/tooling] a recipe comment that would run passes the guard and the tree scan where its double-quoted string closes on a later line (RECIPE_COMMENT in rust/guard/command_rules/src/guards/guard_file_hooks.rs wants the closing quote on the comment's own line), and the scan of the tracked Makefiles (no_recipe_comment_in_the_repository_would_run in guard_file_hooks/tests.rs) lists no *.mk, which the guard itself holds; found reading for the conversion of RECIPE_COMMENT_NEVER_RUNS (523 T88)
      research: rendering
- [ ] T57 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T88, the conversion of `RECIPE_COMMENT_NEVER_RUNS`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T58 [kind: local/tooling] [procedure: process-decision-conversion] conversion 89 of the rollout: `SHELL_COMMAND_CHECKED_FIRST` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T59 [kind: local/tooling] [procedure: process-decision-conversion] conversion 90 of the rollout: `SPEC_VERDICT_READ_ONCE` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
