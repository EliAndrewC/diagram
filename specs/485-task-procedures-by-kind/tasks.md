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
- [ ] T71 [kind: mechanism/tooling] make builder-checks' other delta readers still read develop's merge base, not the tree's own start (485 T69 mended only rust comments): test --dependents (rustc/kept/reach.rs, 'since develop's merge base'), spec-lint --touched and process-idents --delta (L7R_DELTA_BASE in the Makefile's builder-checks recipe) and file-scale --delta - in b3 on 2026-12-15 (HEAD 2334061e9e) a 3-file change read 'no file of the delta (155 named)'; read each from builder_pool::started's base where the registry records one, as rustc/comments.rs's own_start does
      research: rendering
- [ ] T72 [kind: docs/tooling] The Makefile's PROCESS: citations of GATE_PREFLIGHT_FIRST, COORDINATOR_KEPT_AWAKE, NO_POLLING and PLAN_REVIEWED_BEFORE_TICK lack their idents' summaries word for word (15 lines, e.g. Makefile:77, 979, 1098, 1146, 1566), so any builder whose delta touches the Makefile is red at builder-checks' process-idents --delta - found by 485 T69 in b3 on 2026-12-15 (its comment-only Makefile edit reverted for it); make process-cite IDENT=<each> pastes the lines
      research: rendering
- [ ] T73 [kind: docs/tooling] PLAN_REVIEWED_BEFORE_TICK's instructing site .claude/agents/spec-fidelity.md MODE 4 (reviewer_records, blocks_judged) left uncited by 485 T57: the file stands at 24,094 bytes, its md-size baseline, and the two citation lines took it to 24,214 (check md-size, make quick) - trim or split the agent file, then cite both rules
      research: rendering
- [ ] T74 [kind: docs/tooling] a behavior no card rule names, outside PLAN_REVIEWED_BEFORE_TICK's code, its owner unsettled (found by 485 T57, not cited to it): rust/gate/crates/land/src/land/hand_in/review_again.rs - a repair's hand-in owes its plan review (or a procedure task's close-out) again when its section is the ejected commit's, unchanged (461 T136, 461 D21 step 3 rule iv; 485 T19) - rule it PLAN_REVIEWED_BEFORE_TICK's (blocks_judged) or another ident's, then cite it
      research: rendering
- [ ] T75 [kind: docs/tooling] a procedure task (one whose procedure replaces the plan review) cannot tick at its hand-in, so its box is left open: 485 T57 (citation trial 5) handed in with its box open because the hand-in's own tick (486 T05, rust/gate/crates/land/src/land/hand_in/own_tick.rs) refuses a procedure task until its close-out row exists, while the procedure says only 'hand in with make builder-done' - either the procedure says such a task carries 'Leaves open: <task>' (and the close-out ticks it), or own_tick.rs passes over a procedure task whose close-out follows the hand-in; the same gap 485 T27 named for T24
      research: rendering
- [ ] T76 [kind: local/tooling] the close-out-cycle agent (485 T56) runs in the coordinator's tree but does not bring in the task it closes: on its first run (485 T57, citation trial 5, 2026-12-15 ~17:40Z) the tree lacked T57's commit 020dc6bdcd (on staging and task/485-T57 alone), so claims-bundle IDENT= found 9 claims instead of 54 and the quiz regenerated refs.json from the stale tree; it stopped at step 4 and the session merged staging in by hand - the agent's first step takes staging's tip (or the task's hand-in ref) into its tree, with a test, and its steps allow committing the quiz run it makes
      research: rendering
- [ ] T77 [kind: local/tooling] hand_in/procedure.rs section_for gives Section::Owed to a hand-in mixing a procedure task with a default one, and refusal.rs then holds the procedure task on its close-out, where PLAN_REVIEWED_BEFORE_TICK's why.md says the hand-in asks nothing of it (process-drift DRIFTED, fix: code; found by 485 T57's close-out, /diagram/.git/l7r-close-out/485-T57-drift.md)
      research: rendering
- [ ] T78 [kind: local/tooling] plan.rs's door bypass-record always records task::push_held rows, but past review-tier builder the push holds on tier_review_owed rows, so an honored PLAN_REVIEW_OK is recorded against holds never applied (process-drift DRIFTED, fix: code; found by 485 T57's close-out, /diagram/.git/l7r-close-out/485-T57-drift.md)
      research: rendering
- [ ] T79 [kind: local/tooling] procedure/close.rs format_refusal passes any ruling JSON of continue/accept/process-fault without reading its trigger, where PLAN_REVIEWED_BEFORE_TICK's why.md takes a ruling on the format trigger (process-drift DRIFTED, fix: code; found by 485 T57's close-out, /diagram/.git/l7r-close-out/485-T57-drift.md)
      research: rendering
- [ ] T80 [kind: local/tooling] tick/refusal.rs's procedure branch refuses on procedure_owed without reading ask.escaped, where PLAN_REVIEWED_BEFORE_TICK's why.md says PLAN_REVIEW_OK opens procedure-close-owed at the tick and push, recorded (process-drift DRIFTED, fix: code; found by 485 T57's close-out, /diagram/.git/l7r-close-out/485-T57-drift.md)
      research: rendering
- [ ] T82 [kind: local/tooling] plan.rs answer: past review-tier builder the push arm asks only tier_review_owed, never push_owed, so a hand-ticked procedure task with no close-out row is not held at the push, where PLAN_REVIEWED_BEFORE_TICK's push_held holds it (process-drift DRIFTED, fix: code; 485 T57's close-out rerun, /diagram/.git/l7r-close-out/485-T57-drift2.md)
      research: rendering
- [ ] T83 [kind: local/tooling] PLAN_REVIEWED_BEFORE_TICK after trial 5's drift rerun (/diagram/.git/l7r-close-out/485-T57-drift2.md): build_half_later should name the feature-close check's deferral (hand_in.rs section_of, build-half.md, both DRIFTED fix: claim); guard/shared procedure.rs LISTED cited to it is MISLABELED (spec US3's list); 3 CANNOT-TELL for bundle gaps (sections.rs typo_only, status.rs removed_blocks, scope.rs push_scope)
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
