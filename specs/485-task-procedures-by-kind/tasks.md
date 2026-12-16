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
- `tasks/03-t93-to-t95.md`
- `tasks/04-t88-to-t112.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T114 [kind: docs/tooling] the guard's said-once repeat has no ident: rust/guard/shared/src/once.rs and clone_sync_hooks.rs say an unchanged notice in full once then in one line (451 T170: clone-sync 324,104 -> 107,865 characters a session, measured 2026-11-23), a terseness rule outside GUARD_MESSAGE_TERSE's code with its owner unsettled, so 485 T68 left it uncited; rule its ident; also rust/guard/guide/04-writing-a-guard.md says a list gives 'its count, its first row and the command' where listed::SHOWN is 2 (485 T68's source notes)
      research: rendering
- [ ] T127 [kind: local/tooling] procedure/close.rs format_refusal takes any JSON whose ruling is in RULINGS without checking it was ruled on the ident's format trigger, where PLAN_REVIEWED_BEFORE_TICK's why.md takes a round arbiter's ruling on the format trigger (process-drift DRIFTED fix: code, /diagram/.git/l7r-close-out/485-T57-drift2.md; found by 485 T83): a scope accept could stand as the FORMAT evidence
      research: rendering
- [ ] T134 [kind: docs/tooling] spec FR-005, SC-001 and plan D6, D7 still carry the close-out's sampled decision quiz (QUIZ=, the conversion-quiz-every knob) that T130 dropped on the GM's word of 2026-12-16 (request.md) - amend them by spec-cycle to match, with the text that contradicts the amended FR-005 (US2 scenarios 3-4, the edge case, the Input paragraph, plan D5, and task lines T05, T11 (withdrawn) and T40)
      research: rendering
- [ ] T138 [procedure: process-decision-conversion] [kind: local/tooling] second-round conversion `REVIEWER_CALIBRATION` (the GM, 2026-12-16, request.md: 'after making all of these changes do 5 more process conversions with the new system and measure its token spend'): its old-layout decision converted to the new format by the conversion procedure as 485 T130-T133 and T135 leave it (no quiz, the verdict-apply fix kind, slim bundles with rulings carried forward, the scripted close-out, the checklist's pitfalls), its rule sites cited in the bare DECISION.rule form; starts only once T130, T131, T132, T133 and T135 have landed; MEASURED as scratchpad closeout-cost.md measured the first five (each dispatch's minutes, turns and cost-weighted tokens; format findings per run by worth and origin), set beside them in docs/records/measurements/2026-12-16/
      research: rendering
- [ ] T139 [procedure: process-decision-conversion] [kind: local/tooling] second-round conversion `BUILDER_SCHEDULING_POLICY` (the GM, 2026-12-16, request.md: 'after making all of these changes do 5 more process conversions with the new system and measure its token spend'): its old-layout decision converted to the new format by the conversion procedure as 485 T130-T133 and T135 leave it (no quiz, the verdict-apply fix kind, slim bundles with rulings carried forward, the scripted close-out, the checklist's pitfalls), its rule sites cited in the bare DECISION.rule form; starts only once T130, T131, T132, T133 and T135 have landed; MEASURED as scratchpad closeout-cost.md measured the first five (each dispatch's minutes, turns and cost-weighted tokens; format findings per run by worth and origin), set beside them in docs/records/measurements/2026-12-16/
      research: rendering
- [ ] T140 [procedure: process-decision-conversion] [kind: local/tooling] second-round conversion `WHO_MAY_WRITE_WHERE` (the GM, 2026-12-16, request.md: 'after making all of these changes do 5 more process conversions with the new system and measure its token spend'): its old-layout decision converted to the new format by the conversion procedure as 485 T130-T133 and T135 leave it (no quiz, the verdict-apply fix kind, slim bundles with rulings carried forward, the scripted close-out, the checklist's pitfalls), its rule sites cited in the bare DECISION.rule form; starts only once T130, T131, T132, T133 and T135 have landed; MEASURED as scratchpad closeout-cost.md measured the first five (each dispatch's minutes, turns and cost-weighted tokens; format findings per run by worth and origin), set beside them in docs/records/measurements/2026-12-16/
      research: rendering
- [ ] T144 [kind: local/tooling] Remove the lane's stale pre-gate hold on a round-arbiter fix pending outside the batch (rust/gate/crates/lane/src/runner/run/snapshot/pending.rs, its call and pending_hold in snapshot.rs, tests/snapshot/held_out.rs's case): 477 T196 built it to agree with the first pass's fix hold, which 486 T07 took off lane batches (land/cheap.rs task_rows: no tick check under L7R_LANE_BATCH; TASK_TICK_BRANCH.landing_ticks_nothing) - each change was asked fix_hold_landing at its own hand-in, so the hold now keeps on staging a change the first pass would land; red-first: a lane batch whose feature has a fix pending on a task outside it lands (485 T119's finding)
      research: rendering
- [ ] T146 [kind: local/tooling] check-procedures' recorder test is wrap-blind: rust/guard/shared/src/procedure.rs:138's contains(RECORDER) misses a make procedure-close mention wrapped across a line break (verdict-apply.md refused on lane-535, repair r564) - match on whitespace-normalized text, with a test
      research: rendering
- [ ] T148 [kind: local/tooling] a conversion cannot state its tests: check process-idents' tested_behaviors_stated (485 T131) wants each test of the code citing a new-layout ident to name its rule in a comment, but make procedure-close's scope (rust/gate/crates/plan/src/plan/procedure/close/scope.rs) refuses a test file, neither declared in files= nor citing PROCESS: - 485 T136's ROUND_ARBITER_RULES_AT_TRIPWIRE cites 22 code files whose 38 test files hold about 380 tests, listed file by file in its ident.json untested_by_design with the tests that assert a rule named in each why: admit a test file whose added lines are comments naming <IDENT>.<rule>, then state those tests and shrink the entries
      research: rendering
- [ ] T149 [kind: docs/tooling] duplicate rule for the owners' conversions: REVIEW_ON_GREEN_GATE, REVIEW_OWED_ON_OCCASION, REVIEW_ONE_UNIT_PER_DISPATCH, GLYPH_CHECK_HOURLY and PORT_DEFERRED_REVIEWS_RECORDED (unconverted) each carry in decision.md the pair-hooks row's 'at most two rounds per unit per feature (past it the round arbiter rules)', which 485 T136 wrote as ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped, its site rust/guard/src/guards/pair_hooks/review.rs (the review cap's trip) - at each owner's conversion point to round_capped, never record it again
      research: rendering
- [ ] T153 [kind: speed/tooling] make pre-review-figures took 4 min 08 s wall (34 s user) over 554 builder transcripts on 2026-12-16 (UNTIL=2026-12-16T10:27:50Z HOURS=168 N=60 START=2026-12-09T14:48:38Z, docs/process/BUILDER_PRE_REVIEW/measurements/results/2026-12-16T10-27-50Z/figures.txt) where 477 T296's port read the baseline's window in 16.7 s: rust/gate/crates/measure/src/measure/pre_review.rs and pre_review/builders.rs - find where the wall time goes (transcripts now 2-3x larger; the run waits on IO, user 34 s of 248 s) before the BUILDER_PRE_REVIEW check-ins (477 T304, T305) rerun it
      research: rendering
- [ ] T159 [kind: docs/tooling] docs/process/audits/review-tier.md threshold names a fixed window, 'the first twenty findings', closed 2026-11-29T12:04:01Z at 1 of 20 dependent (l7r-lane/findings.jsonl; BUILDER_PRE_REVIEW measurements.jsonl line 3), so the falsifier can never trip again: state a recent window (the last twenty findings read 2 of 20 to 2026-12-09) or a per-check-in one, its choice a ruling (no source names one), with make tier-findings taking that window
      research: rendering
- [ ] T160 [kind: local/tooling] a landings trigger never fires on the lane's landings: rust/gate/crates/checks/src/checks/process_idents/owed.rs counts only '<feature>: T.. ticked (make land)' subjects on origin/main, and since 2026-12-08 tasks are ticked '<feature> T<n> ticked (promoted onto develop, check-<n>)' - git log 99c23064bb..origin/main on 2026-12-16 held 22 make-land subjects against 207 promotion subjects, so REVIEWER_CALIBRATION's 100-landings trigger was never owed (485 T138)
      research: rendering
- [ ] T161 [kind: docs/tooling] ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds's reviewer field (a capped round's accept names its reviewer upheld or overturned, refused without) is uncited at its two sites: rust/gate/crates/arbiter/src/arbiter.rs line 357 (the field's reader) and .claude/agents/round-arbiter.md line 198 (the form's paragraph); REVIEWER_CALIBRATION.too_harsh reads that field, so cite each to the owner first and too_harsh after, a line each (found by 485 T138's site list)
      research: rendering
- [ ] T162 [kind: local/tooling] rust/gate/crates/reviews/src/reviews/calibration/tests.rs line 264: the comment above ledger_of is garbled - a report header string pasted inside it ('A ledger of 20"reviewer | runs | ...\n"each for modal-depiction and modal-form') - restore 'A ledger of 20 rows each for ...'; and name each test's rule (REVIEWER_CALIBRATION.too_harsh, too_lenient, min_runs, unread_said) in its comment so ident.json's untested_by_design entry can go (485 T138, with 485 T148)
      research: rendering
- [ ] T164 [kind: local/tooling] the handout's bundle of small related unlisted tasks (rust/guard/shared/src/builder_queue/policy/bundle.rs, 461 T225: up to two more small unlisted tasks of the pick's feature sharing a touch point join it, at most JOBS_MAX) is a behavior no card rule names: 485 T139 cited it to BUILDER_SCHEDULING_POLICY bare and listed its tests (policy/tests/bundle.rs) untested_by_design - name its rule on that ident's card (a handout's content beside the pick) or rule it another ident's, and cite bundle.rs and its 3 tests to it
      research: rendering
- [ ] T167 [kind: docs/tooling] owners for the side rules of the two guards WHO_MAY_WRITE_WHERE now holds (found by 485 T140's site search): rust/guard/src/guards/builder_confine_hooks/plan.rs (472 T23, a builder's plan read refused naming make plan-section, PLAN_READ_OK; 696 refusals and 343 escapes logged since 2026-12-02 - PLAN_READ_BY_SECTION's?), builder_confine_hooks/background.rs (468 T263, a builder's backgrounded long make run in the foreground; 37 rewrites), spec_commit_hooks/swept.rs (477 T33, the main session's commit sweeping in an agent's edit) and spec_commit_hooks/style.rs (477 T512, a spec agent's British spelling - HOUSE_STYLE_CORRECTED's?) cite no ident; their tests are listed untested_by_design in docs/process/WHO_MAY_WRITE_WHERE/ident.json until an owner is ruled and cited (sleep.rs is T36's)
      research: rendering
- [ ] T168 [kind: docs/tooling] duplicates for the unconverted owners of WHO_MAY_WRITE_WHERE's pointer rules (485 T140): docs/process/LANE_STOPPED_BY_COMMAND/decision.md's guard table carries BUILDER_TREES_FROM_POOL's whole builder-tree row (451 T285) beside its own kill rule; BUILDER_TREES_FROM_POOL/decision.md and EVERYTHING_RUNS_THROUGH_MAKE/decision.md still name WHO_MAY_WRITE_WHERE's old grouping - each owner's conversion drops the copy and points to WHO_MAY_WRITE_WHERE.pool_trees or .make_only
      research: rendering
- [ ] T171 [kind: mechanism/tooling] a saved workflow and the guard change it needs land together, and from staging the script is live in the coordinator's tree (detached at staging) while the hook runs develop's guard binary (scripts/hooks/l7r-hook, 477 T45), so every launch is refused until the pair is promoted - 485 T156's close-out.js spec-fidelity stage vs develop 53d309061f's 7 CLOSE_OUT_TYPES refused 485 T138's close-out (2026-12-16 ~12:3xZ; 485 T166's tests read both from one tree and cannot see it): a check where the skew arises - a staged .claude/workflows/*.js held against develop's rust/guard/src/guards/workflow_hooks.rs at the hand-in or the staging tip, or the coordinator's Workflow launch told the pair awaits promotion
      research: rendering
- [ ] T172 [kind: local/tooling] a coordinator-tree filing (477 T542) run four times appended four plan stubs for one task box: 485 T170's commits 280dfb294e, a24ab7485b, 9226fe4eeb, a2488f4033 (2026-12-16 07:48 to 08:01) each added an identical '### T170' stub and Approach to specs/485-task-procedures-by-kind/plan.md while tasks.md kept one box; T170's builder removed the three spares by hand; make the filing's stub write skip a task id whose stub already stands, and find any other feature's plan holding a task id's stub twice
      research: rendering
- [ ] T175 [kind: docs/tooling] docs/process/procedures/process-decision-conversion.md's Opening check does not say a lane repair's brief skips it (485 T155, builder_brief/procedure.rs Of::repair): the file is 19,997 of its 20,000-byte md-size bar, so the sentence needs a split or trim first
      research: rendering
- [ ] T176 [kind: local/tooling] a procedure task whose open line tasks.md rolled into a tasks/ part is not seen as replacing the plan review: rust/gate/crates/plan/src/plan/procedure.rs's replacing_in reads once::tasks (tasks.md alone, not tasks::open_text's parts), so its tick is not held on its close-out and make procedure-close refuses it as untagged (485 T174 found it; specs/485's tasks/04-t49-to-t59.md holds one procedure line, observed 2026-12-16, method: grep -c 'procedure:' over tasks/*.md)
      research: rendering
- [ ] GM review (make gm-reviewed F=485) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
- [ ] T52 [kind: docs/tooling] no process decision records make file-staged's hold-back of a feature directory the landing's first pass would refuse (468 T13, rust/gate/crates/land/src/land/file_staged/held.rs); COORDINATOR_ONLY_ORCHESTRATES's why.md (filings_own_files) points to it as unrecorded, found by 485 T47's fix round 1 - name its owning ident
      research: rendering
