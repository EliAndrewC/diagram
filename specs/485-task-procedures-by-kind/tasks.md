# Tasks - feature 485, task procedures by kind: the framework and the process-decision conversion kind

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-12 round 3, b502757416; the Affects line and three SC citations changed since, d83817f29d and bea3db3bcd); `plan.md`, its decisions D1 to D9.

**The order** (plan D8): the conversion kind first, ahead of everything else in 485, since 483's next single-decision trial
waits on it. T01 and T02 first, in parallel; T03 and T04 after T02; T05 after T04; T06 after the 483 trial's landing.

**Each task's queue line** (`make queue-add F=485 T=<id> KIND=<kind> ...`, written by the session): T01 `KIND=fix`; T02 `KIND=fix
CRATE="rust/guard/shared rust/gate/crates/task"`; T03 `KIND=fix CRATE="rust/gate/crates/task" WAITS="T02"`; T04 `KIND=fix
CRATE="rust/gate/crates/plan rust/gate/crates/task" WAITS="T02"`; T05 `KIND=fix WAITS="T04"`; T06 `KIND=measurement MEASURES=1
WAITS="483 T<n>"`, the 483 single-decision trial task, not yet filed (observed 2026-12-12, method: grep of 483's tasks.md); 483's trial task waits on 485 T01-T04.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file
(`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its
builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code:
American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t05-to-t49.md`
- `tasks/02-t54-to-t57.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T61 [kind: local/tooling] process-format-bundle carries no text for the sources an ident's history.md cites, so reasons_sourced goes unchecked: run 2 on PLAN_REVIEWED_BEFORE_TICK (pf-prbt-2.md) could not check 8 (243 D1-D5 and research R1/R3, 375 Amendment 11, 451 T84's plan section, 461 plan D4, 461 T75's reason, 485 plan D2/D5, 483 T33's brief; 239 T17's line cut off) - bundle each cited task line whole and plan D<n> block (found by 485 T60)
      research: rendering
- [ ] T63 [kind: mechanism/tooling] a second close-out-cycle dispatch on a task while one runs is not refused, as pool_idle_hooks/amending.rs refuses a second spec-cycle on a feature (477 T295): the close-out-cycle agent (485 T56, .claude/agents/close-out-cycle.md) has no one-a-task guard, so two cycles could both run process-format fix rounds and make procedure-close for one task
      research: rendering
- [ ] T69 [kind: mechanism/tooling] 485 T58's comment-only skip does not fire in a tree started on staging ahead of develop: make builder-checks asks l7r-gate rust comments against develop's merge base, so other tasks' staged work counts as the tree's delta - in b1 on 2026-12-15 (HEAD 81322e07ad, 15 commits past develop) a one-line comment edit to rust/guard answered 'code', '22 of 56 changed file(s) change more than comments (Makefile, docs/generated/make-targets.html, ...)'; read the delta against the tree's own start (the hand-in base it was taken at) instead (Makefile builder-checks, rust/gate/crates/rustc/src/rustc/comments.rs; found by 485 T59, docs/records/measurements/2026-12-15/485-t59-comment-cost/results.md)
      research: rendering
- [ ] T70 [kind: local/tooling] rust/guard's coverage is red on staging's tip (81322e07ad, 2026-12-15): rust/guard/src/guards/review_round_hooks/tests.rs line 742, the 'panic!("{first:?}")' of a let-else on a line of its own, reached by no test - put the message on the let-else's line or make it an assert (common.md: an assertion's message stays on its own line or is left out); found by 485 T59's cover run
      research: rendering
- [ ] GM review (make gm-reviewed F=485) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
- [ ] T50 [kind: docs/tooling] duplicate for WHO_MAY_WRITE_WHERE's conversion: its decision.md line 15 (THE THIN COORDINATOR, HELD BY A GUARD, 461 T129) records the whole of COORDINATOR_ONLY_ORCHESTRATES's coordinator_hooks rules a second time (folded there by 481 T10), and rust/guard/src/guards/coordinator_hooks.rs lines 1-2 cite both idents; found by 485 T47's citation run - WHO_MAY_WRITE_WHERE is unconverted, so the dedup is its conversion's
      research: rendering
- [ ] T51 [kind: local/tooling] procedure-close's scope (rust/gate/crates/plan/src/plan/procedure/close/scope.rs) refuses docs/settings/process-citation-baseline.jsonl, which check process-idents makes a citation run prune: 485 T47 citing PERMIT_SECONDS (coordinator_hooks.rs) and ONE_LINE_COMMANDS (coordinator_hooks/logs.rs) left 2 baseline lines that check refuses until 'check process-idents --prune' drops them, a change outside the opening check's files= - admit the prune's deletions of lines naming a file that cites the ident
      research: rendering
- [ ] T52 [kind: docs/tooling] no process decision records make file-staged's hold-back of a feature directory the landing's first pass would refuse (468 T13, rust/gate/crates/land/src/land/file_staged/held.rs); COORDINATOR_ONLY_ORCHESTRATES's why.md (filings_own_files) points to it as unrecorded, found by 485 T47's fix round 1 - name its owning ident
      research: rendering
- [ ] T64 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `WAIT_BOUNDED_BY_PRODUCER` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
- [ ] T65 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `POOL_TREES_KEPT_BUSY` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
- [ ] T66 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `TASK_TICK_BRANCH` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
- [ ] T67 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `COMPILER_RUNS_SUPERVISED` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
- [ ] T68 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `GUARD_MESSAGE_TERSE` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
