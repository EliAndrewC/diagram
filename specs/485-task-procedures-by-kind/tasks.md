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
- `tasks/02-t61-to-t87.md`
- `tasks/03-t93-to-t94.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T88 [kind: docs/tooling] the tooling waiters' own ceilings have no rule: make wait-for's CEILING_S 5400 (rust/guard/shared/src/wait_for.rs:46, cited PROCESS: WAIT_BOUNDED_BY_PRODUCER bare since 477 T397; its ceiling message in escalation_hooks/owed.rs:321, stall_watchdog_hooks/pass.rs:351) and make verify-wait's 5400 s ceiling and writer-gone exit 5 (scripts/gates/verify_wait.sh:26-33, uncited, owner unsettled) - found by 485 T64's site search; name a rule for them on WAIT_BOUNDED_BY_PRODUCER's card (its wait_ceiling covers only the no-poll guard's added clause) or rule them another ident's, then cite each site
      research: rendering
- [ ] T100 [kind: local/tooling] WAIT_BOUNDED_BY_PRODUCER dead_waiter_reported: rust/guard/src/guards/finished_run_hooks/runs.rs Procs.stale_waiters asks writer-alive.sh about every existing path in a waiter's command line (snapshots and executables skipped) and reports the waiter if any one reads gone, so a waiter on a live log whose line also names an existing file nobody writes (a grep -f pattern file, a directory with an extension) is reported dead - history.md's Reopens 'a waiter reported for a file it does not watch'; shape since 0592142d3d, no instance measured; decide which path is the watched one (e.g. the loop condition's last file operand, as wait.rs proof_of_life takes) with a runs/tests.rs case of a live log beside an unwritten pattern file (found by 485 T64's process-drift)
      research: rendering
- [ ] T102 [kind: local/tooling] a procedure task cannot host another task built inside it: 485 T64 (a conversion, its procedure replacing the plan review) built 485 T35 and named it 'Built here: T35' in its section, yet T35's tick was refused - T35's section is the unfilled stub and tick/refusal.rs inside_refusal asks the host for a CLEAR section verdict, which a procedure task never has (its close-out row stands for it); 2026-12-15 ~20:2xZ, T35 withdrawn by hand to let T64 hand in - a procedure host's close-out row counts as its verdict for a task built inside it, with a test
      research: rendering
- [ ] T103 [kind: docs/tooling] stale comments still saying a box ticks at its promotion onto develop (477 T198), found by 485 T66's TASK_TICK_BRANCH site search: rust/gate/crates/lane/src/lane/ticked_ejected.rs line 2, lane/src/snapshot/reverts.rs line 3, lane/src/runner/run/snapshot/pending.rs line 12, land/src/land/ticked.rs line 10, measure/src/measure/task_time/ticked.rs line 86 - since 486 T05 the box ticks inside the hand-in on staging and reaches develop with it; reword each against TASK_TICK_BRANCH.tick_in_hand_in
      research: rendering
- [ ] T104 [kind: docs/tooling] root CLAUDE.md line 106 says 'make land F= T= NOTE= lands and ticks a task', contrary to TASK_TICK_BRANCH.landing_ticks_nothing (486 T07: a landing ticks nothing, a box ticks inside its hand-in); found by 485 T66, outside its scope (the root cites no ident) - reword it, a line on every launch
      research: rendering
- [ ] T105 [kind: structural/tooling] no process ident owns a round-arbiter fix's state in its tracked arbiter.jsonl rows (486 T16, plan D8): the ejection's revert takes out the rows an ejected task's tick added, reopening its fix (rust/gate/crates/land/src/land/eject_revert/untick.rs, reviews closing/landing.rs); TASK_TICK_BRANCH's why.md (eject_unticks) says no ident owns it - name its owner, found by 485 T66
      research: rendering
- [ ] T111 [kind: local/tooling] TASK_TICK_BRANCH process-format fix round 2 of T66: /diagram/.git/l7r-close-out/485-T66-format2.md, 9 BROKEN; read the source notes /diagram/.git/l7r-handoffs/485-T66-sources.md first
      research: rendering
- [ ] T116 [kind: mechanism/tooling] close-out-cycle and the conversion close-out, from 485 T65's run (docs/records/measurements/2026-12-15/citation-trials/POOL_TREES_KEPT_BUSY.md): the printed builder-brief block resent for each fix round trips the prompt-prefix guard from round 2 (AGENT_PREFIX_OK each time); process-drift's CANNOT-TELL has no route in close-out-cycle.md step 4 (only DRIFTED is a fix round's), here a fourth fix round past the stopping rule's cap; the triage and claims-bundle owe a rerun after that round (3 TOUCHES); process-drift wrote an off-bundle '@0' VERDICT line and make claims-checked exits 1 on it though all 32 claims recorded; a corrected guard-file //! doc line is refused as newly written and comment-form-fix makes it a // line inside the //! block; make task-time prints no line for a task not yet landed
      research: rendering
- [ ] T119 [kind: local/tooling] Is the lane's pre-gate hold on a round-arbiter fix pending on a task outside the batch (rust/gate/crates/lane/src/runner/run/snapshot/pending.rs, tests/snapshot/held_out.rs) still meant under TASK_TICK_BRANCH.landing_ticks_nothing? Settle it: state the hold on the card or file its removal (ask:TASK_TICK_BRANCH-format's ruling, finding 14 of /diagram/.git/l7r-close-out/485-T66-format3.md)
      research: rendering
- [ ] GM review (make gm-reviewed F=485) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
- [ ] T50 [kind: docs/tooling] duplicate for WHO_MAY_WRITE_WHERE's conversion: its decision.md line 15 (THE THIN COORDINATOR, HELD BY A GUARD, 461 T129) records the whole of COORDINATOR_ONLY_ORCHESTRATES's coordinator_hooks rules a second time (folded there by 481 T10), and rust/guard/src/guards/coordinator_hooks.rs lines 1-2 cite both idents; found by 485 T47's citation run - WHO_MAY_WRITE_WHERE is unconverted, so the dedup is its conversion's
      research: rendering
- [ ] T52 [kind: docs/tooling] no process decision records make file-staged's hold-back of a feature directory the landing's first pass would refuse (468 T13, rust/gate/crates/land/src/land/file_staged/held.rs); COORDINATOR_ONLY_ORCHESTRATES's why.md (filings_own_files) points to it as unrecorded, found by 485 T47's fix round 1 - name its owning ident
      research: rendering
- [ ] T65 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `POOL_TREES_KEPT_BUSY` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
- [ ] T66 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `TASK_TICK_BRANCH` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
- [ ] T68 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `GUARD_MESSAGE_TERSE` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
