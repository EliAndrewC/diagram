# Tasks - feature 523, 522's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t05-to-t13.md`
- `tasks/02-t25-to-t36.md`
- `tasks/03-t38-to-t47.md`
- `tasks/04-t37-to-t59.md`
- `tasks/05-t64-to-t67.md`
- `tasks/06-t71.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T74 [kind: docs/tooling] [procedure: close-out] the close-out of 522 T72, the conversion of `LANE_STOPPED_BY_COMMAND`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T72 [kind: docs/tooling] settle by the code and sources what the round arbiter left of `HOOK_EVENTS_LOGGED` (ask:HOOK_EVENTS_LOGGED-format-close, 522 T64 close-out; ruling .git/l7r-close-out/522-T64-HOOK_EVENTS_LOGGED-format-close-ruling.md), in docs/process/HOOK_EVENTS_LOGGED/why.md and history.md: (1) line_fields: whether the 2026-12-07 entry (477 T93, T98) covered a failure anywhere or only the shapes verdict_of reads; (2) program_writes_named: whether the reader was meant from 451 T96 on to count a bound literal and a glob, against that entry leaning to too few names; (3) whether an element of a bound list only run counts as written (display_run in rust/guard/shared/tree_walk/src/tree/program/uses.rs, whose test names none, says it does not): restate, or where it lets a file pass unjudged fix the code with a test; and the 3 text drifts of effect none still recorded DRIFTED in claims-index.json: event_log_hooks.rs tree_of, event_log_hooks/filed.rs filed and pool_task (.git/l7r-close-out/522-T64-drift1.md gives each fix)
      research: rendering
- [ ] T68 [kind: local/tooling] IDLE_SESSION_RUNS_TESTS.unchanged_skipped, two faults of Timer::skipped (rust/guard/upkeep/src/guards/idle_tests_hooks.rs; found by 522 T71, read in the code 2026-12-24; the arming is switched off, so neither shows until the GM turns it on): 136 D10 says the same commit and a clean tree, but the code asks git status with --untracked-files=no, so a tree changed only by a new untracked file is skipped; and it says a red run is run again only once something changed, but a red newest record never skips, so the next Stop's timer runs the whole gate again on the same content
      research: rendering
- [ ] T69 [kind: docs/tooling] docs/process/iteration-loop/part-2.md, 'The idle hours are free' (lines 73-88), says in the present tense that an idle session runs make idle-tests and that the scope lock is relaxed for it; the runs were switched off 2026-09-06 (IDLE_SESSION_RUNS_TESTS.arming_off) and the lock was retired by feature 185: say so there, pointing to the ident (found by 522 T71)
      research: rendering
- [ ] T73 [kind: local/tooling] docs/settings/process-citation-baseline.jsonl holds a stale row: rust/gate/crates/task/src/builder_done/trailer.rs TAIL (4 << 20), whose file 497 T92 moved to rust/gate/crates/task_brief/ on 2026-12-20; check process-idents is red on it outside a delta read and make doc-checks fails for every tree, and a conversion's hand-in refuses the prune (522 T71, 2026-12-24): drop the row with scripts/gates/l7r-gate.sh check process-idents --prune
      research: rendering
- [ ] T75 [kind: docs/tooling] [procedure: close-out] the close-out of 522 T71, the conversion of `IDLE_SESSION_RUNS_TESTS`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T78 [kind: local/tooling] [procedure: process-decision-conversion] conversion 71 of the rollout: `PLAN_READ_BY_SECTION` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T79 [kind: local/tooling] [procedure: process-decision-conversion] conversion 72 of the rollout: `POOL_TREE_PREWARMED` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T82 [kind: local/tooling] [procedure: process-decision-conversion] conversion 73 of the rollout: `PORT_DEFERRED_REVIEWS_RECORDED` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T83 [kind: local/tooling] [procedure: process-decision-conversion] conversion 74 of the rollout: `PUSH_NEEDS_GREEN_GATE` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T84 [kind: local/tooling] [procedure: process-decision-conversion] conversion 75 of the rollout: `PYTHON_FUNCTION_STATEMENT_CAP` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T85 [kind: local/tooling] [procedure: process-decision-conversion] conversion 76 of the rollout: `PYTHON_TYPECHECK_ONE_SHOT` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T86 [kind: local/tooling] [procedure: process-decision-conversion] conversion 77 of the rollout: `QUOTE_CHECK_SETTLED_BY_OTHER_FIX` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T87 [kind: local/tooling] [procedure: process-decision-conversion] conversion 78 of the rollout: `README_WRITTEN_BY_GM` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T88 [kind: local/tooling] [procedure: process-decision-conversion] conversion 79 of the rollout: `RECIPE_COMMENT_NEVER_RUNS` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T90 [kind: local/tooling] [procedure: process-decision-conversion] conversion 80 of the rollout: `RECORD_CHECKS_OWED_BY_WORDS` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T77 [detection] [kind: local/tooling] the claims-file guard (rust/guard/tree_rules/src/guards/claims_file_hooks.rs) reads less and more than LARGE_FILE_EDITED_BY_TOOL decided: its VERB list lets a shell command open or overwrite the research claims sheet by a program it does not name (cut, sort, tac, dd of=, ln -f each passed, driven through the hook 2026-12-24), against sheet_hand_refused; and it refuses a mere mention, against mention_passes - an ls of the sheet with 2>&1, whose > it reads as a redirect into the sheet, and a sed, perl or heredoc script editing another file whose text names the sheet (10 of the 16 firings of 2026-12-01 to 12-23 in make guard-log GUARD=claims-file: 8 mentions, 2 listings); fix both with a case each in tests/hooks/test-claims-file-hooks.sh
      research: rendering
- [ ] T81 [kind: docs/tooling] the help line of make lines (Makefile, the lines target) still names the claims file among the coordination files it prints, though the claims-file guard refuses make lines on it and names make research-claims (LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused): take the claims file out of that help line
      research: rendering
- [ ] T89 [kind: docs/tooling] [procedure: close-out] the close-out of 523 T05, the conversion of `LARGE_FILE_EDITED_BY_TOOL`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
