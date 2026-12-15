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
- `tasks/02-t54.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T56 [kind: local/tooling] a close-out cycle agent, as spec-cycle and tier-cycle are (the GM, 2026-12-15: "Why am I seeing so much chatter in the main session? ... why is that not happening in a subagent?"): a conversion task's close-out - process-format and its fix rounds under the stopping rule, the decision quiz (writer, readers, grader), process-drift on the task's citations, the claims triage, the round-arbiter asks it owes, make procedure-close, the figures file and the hand-in - runs in ONE dispatched agent (.claude/agents/close-out-cycle.md, its own guards' allowances as spec-cycle's) that returns one line; measured: citation trial 4's close-out took about 25 main-session turns of dispatch, record and narration; the procedure's 'run by the session' becomes 'one close-out-cycle dispatch'
      research: rendering
- [ ] T57 [kind: local/tooling] [procedure: process-decision-conversion] citation trial 5 of 5 (the GM's gate, 2026-12-13): `PLAN_REVIEWED_BEFORE_TICK` cited after its pre-citation format pass (485 T55), its close-out run by ONE close-out-cycle dispatch (485 T56) - the first trial whose close-out runs off the main session; MEASURED: minutes, tokens, sites found and missed (process-drift on its citations), duplicates, procedure changes, and the main-session turns the close-out cost (trial 4: about 25)
      research: rendering
- [ ] T58 [kind: local/tooling] a builder skips its compile and checks for a comment-only change (the GM, 2026-12-15: "if we're only updating comments then we should probably not even have the builders recompile, since that can happen at the promotion phase"): make builder-checks (and builder-done's first pass) read the task's diff; where every changed line of a .rs file is a plain // comment (not /// or //!, which rustdoc and clippy read - lane-486's r530 met clippy's doc_lazy_continuation on a //! line) and every other changed line is a # comment in a shell file or the Makefile or a .md line, it runs no build, test, cover or lint and says so, the correctness tier's promotion running them as always; a /// or //! line changed runs clippy alone on that crate; and a PROCESS: citation is written as a plain // comment wherever it stands (485 T54's sweep rewrites the doc-comment ones), so citing costs builders no compile
      research: rendering
- [ ] T59 [kind: docs/tooling] what a comment-only change costs a builder, split (the GM, 2026-12-15: "does it take 4 to 9 minutes for the Rust compiler to run on our codebase?! Like just for updating comment?!"): the citation trials' make builder-checks took 8 min (485 T24: measure, checks, guard; 'under memory pressure'), 4 min (T33), 9 min (T39: 'the build slot shared with a landing') - measure, on one crate (rust/guard) after a one-line // comment edit, in a free pool tree: the incremental build, the test binaries' build, the test run, the coverage build and run, clippy, and any wait on the build slot or memory gate, each timed; report which parts a comment edit forces and which the check cache or incremental compilation spares - sizing 485 T58's skip
      research: rendering
- [ ] T61 [kind: local/tooling] process-format-bundle carries no text for the sources an ident's history.md cites, so reasons_sourced goes unchecked: run 2 on PLAN_REVIEWED_BEFORE_TICK (pf-prbt-2.md) could not check 8 (243 D1-D5 and research R1/R3, 375 Amendment 11, 451 T84's plan section, 461 plan D4, 461 T75's reason, 485 plan D2/D5, 483 T33's brief; 239 T17's line cut off) - bundle each cited task line whole and plan D<n> block (found by 485 T60)
      research: rendering
- [ ] T62 [kind: docs/tooling] PLAN_REVIEWED_BEFORE_TICK's ruled format edit before citation trial 5 (the round arbiter, ask:prbt-format-run3, continue, no fourth run; ruling: /tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/ruling-prbt-format-run3.json; findings: /tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/pf-prbt-3.md): one edit to docs/process/PLAN_REVIEWED_BEFORE_TICK applying 16 of run 3's 17 by their FIX lines (239 T17 none owed, 485 T61); the 461 plan D4 figures, the 461 T75 rejection reason and whether PLAN_REVIEW_OK opens procedure-close-owed taken from their source or test, else 'unexplained'; the PLAN_REVIEW_OK clarification in why.md's escape_when_held, not the card; 451 T141, T307, T308 entries in pointer form; then check process-idents and md-size green
      research: rendering
- [ ] T65 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `POOL_TREES_KEPT_BUSY` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
- [ ] T66 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `TASK_TICK_BRANCH` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
      research: rendering
- [ ] T68 [kind: local/tooling] [procedure: process-decision-conversion] from-scratch conversion `GUARD_MESSAGE_TERSE` (the GM, 2026-12-15: "finish this round of tooling fixes and finish all 5 of the trials, then do 5 additional from-scratch process builder rewrites to see how that goes as compared to the 5 trials you have done which were already partially converted to the new format, so that we have a basis of comparison. But do not do the entire roll-out"): its old-layout decision.md converted to the new format (card, why.md, history.md, ident.json) by the conversion procedure, then its rule sites cited in the bare DECISION.rule form (485 T54), its close-out run by one close-out-cycle dispatch (485 T56); MEASURED as the five trials were (minutes, tokens, sites found and missed, duplicates, format runs, procedure changes, main-session turns), its figures beside the trials' for the GM's comparison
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
