# Tasks - feature 483, the process ident directory's format: one pilot ident for the GM's review, and the summary on each citation

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07, 2026-12-08 and 2026-12-09); `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, judged FAITHFUL with it in the plan's round 1, 25a4d67abd); `plan.md`, its decisions D1 to D10.

**The order** (plan D1; the tooling before the pilot is the coordinating session's instruction of 2026-12-08, under spec FR-011): the tooling first, so the pilot lands passing the checks. T01, both layouts, first; T02, the summary, after T01 (they share `ident.rs`, and the card's check needs T01's layout); T03, the pilot, after T01 and T02; T04, 482's proposal, at any time. The rollout to the other 103 idents is no task here: it waits on the GM's review of the pilot and is a later amendment (spec Scope, FR-001). Amended 2026-12-09 (spec US5, plan D9, D10): T06, the check and the generated references file, then T07, the pilot revised (WAITS T06).

**Each task's kind and its queue line** (`make queue-add F=483 T=<id> KIND=<kind> ...`, written by the session): T01 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES=".claude/agents/process-drift.md .claude/agents/claims-triage.md"`; T02 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES="Makefile" WAITS="T01"`; T03 `KIND=fix FILES="docs/process/COORDINATOR_ONLY_ORCHESTRATES rust/guard/src/guards/coordinator_hooks.rs docs/gm-rulings.md" WAITS="T01 T02"`; T04 `KIND=fix FILES="specs/483-process-ident-format"`.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T09 refs.json goes stale on a change outside its ident (483 T07, plan D10): its named_by list moves whenever a file starts or stops naming the ident (26 files for COORDINATOR_ONLY_ORCHESTRATES on 2026-12-09, 14 under specs/483-*), so a coordinator's file-staged commit or another builder's doc edit makes check process-idents refuse that ident, which --delta (process_idents.rs named()) charges to no one's delta; and branches regenerating it conflict on the one file at the hand-in - before the rollout to 106 idents, decide whether named_by stays stored, the refusal names the file that moved it, or the hand-in regenerates refs.json; SETTLED by the GM 2026-12-12 (request.md): refs.json stays stored and is regenerated at landing, only for the idents whose naming files the batch changed - built as T32
      research: rendering
- [ ] T10 COORDINATOR_ONLY_ORCHESTRATES's run measurements/results/2026-12-09T15-33-17Z/ counts 476 escapes since 2026-11-28 (253 coordinator-edit-ok, 181 carry-here-ok), about 40 a day against docs/process/audits/coordinator-guard.md's falsifier threshold of three a day: weigh it in a history.md entry (the threshold, the escapes' causes - the 2026-11-28 bypass's carries among them - or the rule) at the guard's next audit; 483 T07 indexed the run unweighed
      research: rendering
- [ ] T13 FOLDED INTO T14 (its two checks are on T14's list; 2026-12-11) - [kind: local/tooling] with the roll-out (the GM, 2026-12-11, 483 request.md): escape tokens and idents kept apart - an escape is always written as a backticked literal token, and check-process-idents refuses an ident name ending in _OK (every escape ends so, no ident of 106 does); the roll-out's checklist in pilot.md gains the line
      research: rendering
- [ ] T18 [kind: local/tooling] the history quiz's question-writer, reader and grader defined as agent types (.claude/agents/), each with its tools and model, so make history-quiz's bundle dispatches them typed rather than as general-purpose (filed by 483 T16's build half, 2026-12-11)
      research: rendering
- [ ] T19 [kind: mechanism/tooling] with the roll-out (the GM, 2026-12-12, 477 request.md): a change to a guard's or tool's behavior is written into its process decision, enforced - a new or changed exit, refusal or setting in tooling cites DECISION.rule (never a bare ident) for a new-layout ident, so check-process-idents refuses it until the rule exists in that decision's CLAUDE.md; and builder-done or the plan review asks, of a delta that adds or changes such an exit, which rule it adds or changes, naming the decision's files as owed in the same hand-in
      research: rendering
- [ ] T20 [kind: local/tooling] after 477 T384: run plan-split on 483 so the five decisions (D1, D3, D4, D7, D8) move from plan-decisions-done.md into T384's decisions part, then delete plan-decisions-done.md and the pointer line (round arbiter ask:plan-483-size-deadlock: the temporary measure's only undo)
      research: rendering
- [ ] T21 [kind: local/tooling] a new agent definition (.claude/agents/process-format.md, 483 T14) is not dispatchable by its type in the running coordinating session - agent types load at session start - so its first run went out as general-purpose reading the definition (2026-12-12); make builder-done or the landing say a new agent definition needs a session restart to dispatch by type, and the brief or bundle line print the general-purpose fallback
      research: rendering
- [ ] T28 FOLDED INTO T30 (2026-12-12) - [kind: local/tooling] make history-quiz demands all three readers on every run, against T16's own cost rule (the GM's 2026-12-11 limits: the full-source control on the pilot only; a rerun reuses the stored questions with the reader and grader only) - 2026-12-12's rerun after 483 T23 was graded by hand outside the tool; let a run name its readers (READERS=reader) and grade what it has
      research: rendering
- [ ] T34 [kind: local/tooling] make arbiter-nit cannot apply a nit to a spec: nit_answers (rust/gate/crates/arbiter/src/arbiter/fixes.rs:420) reads a body only for a modal: subject, so a spec unit's nit (round:spec-fidelity|483-process-ident-format#spec@5, OLD "and 483 T31's line say 12)" NEW "says 12)") is refused 'must hold NEW and no longer OLD' after the edit is made (2026-12-12, 483 T29); without SPECIFY_FEATURE it refuses earlier, 'has no accept ruling on a round', reading the active feature's rulings with an empty trigger
      research: rendering
- [ ] T35 [kind: local/tooling] make file-staged regenerates an ident's refs.json from the clone's working tree (483 T32, rust/gate/crates/land/src/land/process_refs.rs filed, checks' process_idents/refs/refresh.rs): another agent's uncommitted or untracked draft in that ident's own directory, or an untracked file its own files name, enters the committed names list, so staging's check process-idents refuses the ident stale once filed - skip (and say) an ident whose directory holds a change the filing does not commit, or regenerate in the tree 477 T355's by-ref filing takes the commits from
      research: rendering
- [ ] T36 [kind: local/tooling] the pilot's decision quiz rerun with scenario questions (T30's last part, FR-031, SC-019; agent dispatches a builder may not make): make decision-quiz IDENT=COORDINATOR_ONLY_ORCHESTRATES asks the question-writer for about 14 scenario questions (at least 10, from Q15) beside the 14 history ones, then a reader-alone run (READERS=reader) and the grader; each confidently wrong answer: the pilot's files edited from the key's named source, make process-refs, a rerun, until the summary's bar reads PASS
      research: rendering
- [ ] T41 [kind: local/tooling] the decision quiz's blindness leaks: reading any file under docs/process/<IDENT>/ attaches that directory's CLAUDE.md card to the agent (the harness's auto-load), so the question-writer saw the pilot's card (2026-12-12) - the writer's bundle should copy the sources it may read elsewhere, never point into the ident's directory
      research: rendering
- [ ] T42 [kind: docs/tooling] the builder-stop hold (rust/guard/src/guards/builder_stop_hooks.rs, 451 T84, T83's background rule 464 T83) and make decide's deferral form (rust/gate/crates/plan/src/plan/lint/deferral.rs, 451 T17, DEFER_FORM_OK: 36 escapes logged under plan-gate since 2026-11-28) cite no process ident; 481 T16 sorted their guard-table rows into PLAN_REVIEWED_BEFORE_TICK's history, which 483 T40's conversion ruled out of that decision (its other_holds rule) - give each its own ident or home at the roll-out
      research: rendering
      folded in: make decide's lint (rust/gate/crates/plan/src/plan/lint.rs: a GM quote, a figure the request lacks, the GM's words only on the task line, every finding in one run) cites no process ident either; 483 T45 ruled it out of PLAN_REVIEWED_BEFORE_TICK (other_holds) - its home with the deferral form's
- [ ] T45 [kind: docs/tooling] the third trial's first process-format fix round on PLAN_REVIEWED_BEFORE_TICK (483 T40; stopping rule: at most two): the 26 findings of run 1 with 483 T44's test-derived check, 9 of them tested behaviors the files did not state (/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/prbt-pf-verdict-1.md) - each from its source; then the session reruns process-format and, after the last round, one decision quiz judges whether the cheaper process caught what the quiz would (the GM, 2026-12-12)
      research: rendering
- [ ] GM review (make gm-reviewed F=483) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
