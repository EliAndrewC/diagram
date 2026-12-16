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
- [ ] T123 [kind: local/tooling] a tick's plan-archive takes another, still-open task's repair section: 485 T75's tick (9386f72658, 2026-12-15 ~23:3xZ) archived '### T76 repair r554 (...)' and its Approach out of specs/485-task-procedures-by-kind/plan/32-t112-to-t113.md (-41 lines) into archive/plan-done/062-T75-T76.md while T76's box stood open - the archive moves only the ticked tasks' own sections (a 'T<n> repair' heading is T<n>'s, archived only when T<n> ticks), with a test
      research: rendering
- [ ] T126 [kind: local/tooling] close-out-cycle: a scope waiver's ruling must name each path tree-relative - procedure-close's Waiver::names matches the refused path as a whole word, so 485 T68's ask:485-T68-scope (paths prefixed /diagram/.worktrees/coordinator/) waived nothing and cost a second ask (ask:485-T68-scope-paths); say it in .claude/agents/close-out-cycle.md and the round arbiter's file, or have Waiver::names strip the tree root (485 T68's figures)
      research: rendering
- [ ] T127 [kind: local/tooling] procedure/close.rs format_refusal takes any JSON whose ruling is in RULINGS without checking it was ruled on the ident's format trigger, where PLAN_REVIEWED_BEFORE_TICK's why.md takes a round arbiter's ruling on the format trigger (process-drift DRIFTED fix: code, /diagram/.git/l7r-close-out/485-T57-drift2.md; found by 485 T83): a scope accept could stand as the FORMAT evidence
      research: rendering
- [ ] T129 [kind: mechanism/tooling] close-out-cycle's own fix-round brief (485 T121 item b, from 485 T66's close-out): in the coordinator's tree route the cycle's make builder-brief of a filed fix round is refused on the scheduling policy's pick, on the builder count (builder_tree.rs over_cap, the runner's own briefs alone outside it) and as the lane's runner's (a filed tooling task joins the run list's end, pool-run), so each of T66's 3 fix rounds (T106, T111, T118) cost a main-session resume; T121 made the cycle stop naming the filed round. Wanted: a fix round of a close-out briefed by the cycle itself - e.g. the round run at the run list's head by the lane's runner with a wait the cycle can hold in its turn, or a close-out brief outside the cap like the runner's - one builder per task kept
      research: rendering
- [ ] T131 [kind: local/tooling] the process-format bundle is 62% the tests of the code citing the ident (GUARD_MESSAGE_TERSE's 2026-12-15T23:31Z bundle: 107 KB of 173 KB, for the one rule tested_behaviors_stated) and every run judges the bundle whole - (a) carry the previous run's verdict and the diff since into runs 2 and 3, which judge the changed text and the previous run's BROKEN items only; (b) the tests section narrows to the behaviors the card states (or tested_behaviors_stated becomes a checked rule); measured before and after on the same ident's bundle bytes and a run's weighted tokens - SETTLED (the GM, 2026-12-16 ~05:20Z, on the session's per-round measurement: 'Okay sure let's try doing all of that'): (b) is the mechanical check - tested_behaviors_stated becomes a checked rule of l7r-gate check process-idents (the static checks' process-ident checker) (each test the bundle would list names a behavior the card states, or is listed as untested by design), and the bundle's tests section is dropped; it drew 131 of 520 findings (25%), scratchpad format-findings.md
      research: rendering
- [ ] T134 [kind: docs/tooling] spec FR-005, SC-001 and plan D6, D7 still carry the close-out's sampled decision quiz (QUIZ=, the conversion-quiz-every knob) that T130 dropped on the GM's word of 2026-12-16 (request.md) - amend them by spec-cycle to match, with the text that contradicts the amended FR-005 (US2 scenarios 3-4, the edge case, the Input paragraph, plan D5, and task lines T05, T11 (withdrawn) and T40)
      research: rendering
- [ ] T136 [procedure: process-decision-conversion] [kind: local/tooling] second-round conversion `ROUND_ARBITER_RULES_AT_TRIPWIRE` (the GM, 2026-12-16, request.md: 'after making all of these changes do 5 more process conversions with the new system and measure its token spend'): its old-layout decision converted to the new format by the conversion procedure as 485 T130-T133 and T135 leave it (no quiz, the verdict-apply fix kind, slim bundles with rulings carried forward, the scripted close-out, the checklist's pitfalls), its rule sites cited in the bare DECISION.rule form; starts only once T130, T131, T132, T133 and T135 have landed; MEASURED as scratchpad closeout-cost.md measured the first five (each dispatch's minutes, turns and cost-weighted tokens; format findings per run by worth and origin), set beside them in docs/records/measurements/2026-12-16/
      research: rendering
- [ ] T137 [procedure: process-decision-conversion] [kind: local/tooling] second-round conversion `BUILDER_PRE_REVIEW` (the GM, 2026-12-16, request.md: 'after making all of these changes do 5 more process conversions with the new system and measure its token spend'): its old-layout decision converted to the new format by the conversion procedure as 485 T130-T133 and T135 leave it (no quiz, the verdict-apply fix kind, slim bundles with rulings carried forward, the scripted close-out, the checklist's pitfalls), its rule sites cited in the bare DECISION.rule form; starts only once T130, T131, T132, T133 and T135 have landed; MEASURED as scratchpad closeout-cost.md measured the first five (each dispatch's minutes, turns and cost-weighted tokens; format findings per run by worth and origin), set beside them in docs/records/measurements/2026-12-16/
      research: rendering
- [ ] T138 [procedure: process-decision-conversion] [kind: local/tooling] second-round conversion `REVIEWER_CALIBRATION` (the GM, 2026-12-16, request.md: 'after making all of these changes do 5 more process conversions with the new system and measure its token spend'): its old-layout decision converted to the new format by the conversion procedure as 485 T130-T133 and T135 leave it (no quiz, the verdict-apply fix kind, slim bundles with rulings carried forward, the scripted close-out, the checklist's pitfalls), its rule sites cited in the bare DECISION.rule form; starts only once T130, T131, T132, T133 and T135 have landed; MEASURED as scratchpad closeout-cost.md measured the first five (each dispatch's minutes, turns and cost-weighted tokens; format findings per run by worth and origin), set beside them in docs/records/measurements/2026-12-16/
      research: rendering
- [ ] T139 [procedure: process-decision-conversion] [kind: local/tooling] second-round conversion `BUILDER_SCHEDULING_POLICY` (the GM, 2026-12-16, request.md: 'after making all of these changes do 5 more process conversions with the new system and measure its token spend'): its old-layout decision converted to the new format by the conversion procedure as 485 T130-T133 and T135 leave it (no quiz, the verdict-apply fix kind, slim bundles with rulings carried forward, the scripted close-out, the checklist's pitfalls), its rule sites cited in the bare DECISION.rule form; starts only once T130, T131, T132, T133 and T135 have landed; MEASURED as scratchpad closeout-cost.md measured the first five (each dispatch's minutes, turns and cost-weighted tokens; format findings per run by worth and origin), set beside them in docs/records/measurements/2026-12-16/
      research: rendering
- [ ] T140 [procedure: process-decision-conversion] [kind: local/tooling] second-round conversion `WHO_MAY_WRITE_WHERE` (the GM, 2026-12-16, request.md: 'after making all of these changes do 5 more process conversions with the new system and measure its token spend'): its old-layout decision converted to the new format by the conversion procedure as 485 T130-T133 and T135 leave it (no quiz, the verdict-apply fix kind, slim bundles with rulings carried forward, the scripted close-out, the checklist's pitfalls), its rule sites cited in the bare DECISION.rule form; starts only once T130, T131, T132, T133 and T135 have landed; MEASURED as scratchpad closeout-cost.md measured the first five (each dispatch's minutes, turns and cost-weighted tokens; format findings per run by worth and origin), set beside them in docs/records/measurements/2026-12-16/
      research: rendering
- [ ] T143 [kind: local/tooling] tested_behaviors_stated's baseline sorted. docs/settings/tested-behaviors-baseline.jsonl (485 T131) counts 2,657 tests in 342 ident-file rows of the ten new-layout idents' citing code that name no card rule. Each test should cite the rule it asserts as <IDENT>.<rule> in its doc or body comment (a suite case in its section's # comment), or be listed in ident.json's untested_by_design with why, and its row lowered or taken out. TASK_TICK_BRANCH (809) and PLAN_REVIEWED_BEFORE_TICK (430) are the largest.
      research: rendering
- [ ] T144 [kind: local/tooling] Remove the lane's stale pre-gate hold on a round-arbiter fix pending outside the batch (rust/gate/crates/lane/src/runner/run/snapshot/pending.rs, its call and pending_hold in snapshot.rs, tests/snapshot/held_out.rs's case): 477 T196 built it to agree with the first pass's fix hold, which 486 T07 took off lane batches (land/cheap.rs task_rows: no tick check under L7R_LANE_BATCH; TASK_TICK_BRANCH.landing_ticks_nothing) - each change was asked fix_hold_landing at its own hand-in, so the hold now keeps on staging a change the first pass would land; red-first: a lane batch whose feature has a fix pending on a task outside it lands (485 T119's finding)
      research: rendering
- [ ] T146 [kind: local/tooling] check-procedures' recorder test is wrap-blind: rust/guard/shared/src/procedure.rs:138's contains(RECORDER) misses a make procedure-close mention wrapped across a line break (verdict-apply.md refused on lane-535, repair r564) - match on whitespace-normalized text, with a test
      research: rendering
- [ ] T147 [kind: local/tooling] a close-out stage run as general-purpose under 485 T145's fallback opens its prompt 'Read .claude/agents/<type>.md and act as that agent.', its CLOSE-OUT line second, so make ledger-owed SUBJECT= (ledger_passes/pick.rs, the prompt's first non-empty line) takes none of its passes and the pass log may not count a general-purpose stage as its check at all - settle whether the fallback's judgments owe ledger rows and write them (.claude/workflows/close-out.js, rust/gate/crates/reviews/src/reviews/ledger_passes/pick.rs)
      research: rendering
- [ ] GM review (make gm-reviewed F=485) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
- [ ] T50 [kind: docs/tooling] duplicate for WHO_MAY_WRITE_WHERE's conversion: its decision.md line 15 (THE THIN COORDINATOR, HELD BY A GUARD, 461 T129) records the whole of COORDINATOR_ONLY_ORCHESTRATES's coordinator_hooks rules a second time (folded there by 481 T10), and rust/guard/src/guards/coordinator_hooks.rs lines 1-2 cite both idents; found by 485 T47's citation run - WHO_MAY_WRITE_WHERE is unconverted, so the dedup is its conversion's
      research: rendering
- [ ] T52 [kind: docs/tooling] no process decision records make file-staged's hold-back of a feature directory the landing's first pass would refuse (468 T13, rust/gate/crates/land/src/land/file_staged/held.rs); COORDINATOR_ONLY_ORCHESTRATES's why.md (filings_own_files) points to it as unrecorded, found by 485 T47's fix round 1 - name its owning ident
      research: rendering
