# Tasks - feature 495, a further successor claimed by make task-move (489 D9)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t15.md`
- `tasks/03-t18-to-t55.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T63 [kind: local/tooling] The shared reader of a command's writes does not know git stage, git add's other name: GIT_WRITES in rust/guard/shared/records/src/tree/git.rs lists 17 verbs and not stage, so a git stage run in the mirror is no write to the guards that read it where the same git add is one, and CONFLICT_MARKERS_NEVER_STAGED takes a git stage to follow every change of the command (found by reading in 495 T19, 2026-12-19); add it, red-first, and take the git stage half of that decision's gap out of its card
      research: rendering
- [ ] T72 [kind: local/tooling] builder-confine misses a write whose path is built from shell variables in a loop: 495 T68's builder wrote four files under /tmp by such a loop on 2026-12-20 unrefused, and was then refused their deletion by plain path; judge the loop's write as the plain one is, or say in the refusal of the deletion where such a file goes
      research: rendering
- [ ] T78 [kind: local/tooling] spec-lint's checks 7 to 10 are no process decision's: rust/gate/crates/checks/src/checks/spec_lint.rs check_duplicate_tasks (449 T142, 474 T23, 477 T183), check_archive_parts (477 T381), check_waits (494 T60) and spec_lint/plan_twice.rs (477 T479, T520) judge a feature's task, plan and archive files, cited to SPEC_LINTED_BEFORE_REVIEW alone by 495 T77 - rule whose they are, name their rules on that card and cite them
      research: rendering
- [ ] T79 [kind: local/tooling] spec-lint check 2 holds out verbatim records by paths that have moved: RECORDS in rust/gate/crates/checks/src/checks/spec_lint.rs names dev/*-log/, of which git tracks no file now, while the logs stand under docs/records/ (run-log.md, perf-log.md, idle-log.md, bypass-log.md, review-ledger/), so a WITHDRAWN: text quoted in one would be named as still standing - hold out where they stand now, with a test
      research: rendering
- [ ] T89 [kind: mechanism/tooling] a tool build of l7r-gate cut by a builder's timeout 170 (make decide, not followed from call to call as builder-checks is) leaves stale incremental state, and the link repair (451 T142) drops only the crates the linker names, once a run: 495 T80 ran make decide 3 times on 2026-12-20 before it linked (land, lane_dispatch, plan; then checks, task; then the rest), after 6 cut calls. The repair goes on until the link holds, or the tool build outlives its call
      research: rendering
- [ ] T94 [kind: mechanism/tooling] make builder-checks' file-scale, spec-lint and comment-form steps (Makefile) still run l7r-gate with L7R_GATE_STALE_OK=1 and take a stale binary's green, the fault 495 T88 mended for process-idents alone: a builder that edits one of those checks reads the old code's answer; where the delta touches GATE_SOURCES ask the fresh build first there too, its failure to build said once and not once a step (found by reading in T88, no false green of theirs seen, 2026-12-20)
      research: rendering
- [ ] T96 [kind: mechanism/tooling] no check refuses a path to a file under docs/process/<IDENT>/ that does not exist (a deleted decision.md, a renamed why.md): 495 T91 swept 12 sites naming FILE_LINE_CAP, HISTORY_NEVER_REWRITTEN, MEASURED_MAX_BUILDERS, PUSH_NEEDS_GREEN_GATE and BUILDER_PRE_REVIEW decision.md by hand (BUILDER_PRE_REVIEW's already dead in rust/gate/crates/measure_session/src/measure/pre_review.rs); a check over code, comments and docs outside specs/ and docs/records/ that names each such dead path, fixtures in tempdir tests aside, would catch the next conversion's leftovers (495 T87's dry run, docs/records/measurements/2026-12-20/495-t87-conversion-dry-run/results.md)
      research: rendering
- [ ] T97 [procedure: process-decision-conversion] [kind: local/tooling] conversion trial 12 of at most twenty: `HOUSE_STYLE_CORRECTED` (the GM, 2026-12-20: up to twenty trials, one at a time, the fixes in between; success is 2-3 clean in a row, and the count of three starts with this trial; his go before any rollout): its old-layout decision converted to the new format by the conversion procedure, its rule sites cited in the bare rule form; filed once trial 11's fixes 495 T80, T84, T85 and 497 T85 were on develop; measured as trial 11 (T77) was, with its context at the first write of CLAUDE.md and at the hand-in; successful if it leaves no obvious problem to fix and no obvious improvement to make
      research: rendering
- [ ] T98 [kind: local/tooling] HOUSE_STYLE_CORRECTED: the tools' house-style writers (house_style_hooks.rs americanize, americanize_within, americanize_record, americanize_json, british_outside_quotes; called from arbiter.rs, claims/reply.rs, owed/leaves.rs, owed/answers/cli.rs, plan/record.rs, record/apply_edits.rs, reviews/gm_review.rs, reviews/ledger_passes/rows.rs, spec_commit_hooks/style.rs; changed by 385 T78, 449 T81, T242, 477 T69, T512) are a behavior no card rule names: 495 T97 cited the five functions bare - name the rule on HOUSE_STYLE_CORRECTED's card (text a tool writes from an agent's reply or into a record follows the table, quotations held, a JSON record's straight quotes corrected) or rule it another ident's, and cite the callers
      research: rendering
- [ ] GM review (make gm-reviewed F=495) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
- [ ] GM review (make gm-reviewed F=495) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
- [ ] T93 [kind: local/tooling] PLAN_LINTED_BEFORE_REVIEW: the plan lint takes a bare date as a one-shot label: unlabeled_unit_figure and unlabeled_count (rust/gate/crates/plan/src/plan/lint.rs) match one_shot_pattern (rust/gate/crates/core/src/checks.rs), observed and a date alone, where why.md asks for observed <YYYY-MM-DD>, method: <how>; fix: code, reading the whole label 495 T81 put in core checks.rs (ONE_SHOT_LABEL), with a ruling on the semicolon form, which SPLIT_UNIT cuts in two; effect: a plan figure dated with no method passes unlabeled
      research: rendering
