# Tasks - feature 483, the process ident directory's format: one pilot ident for the GM's review, and the summary on each citation

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07, 2026-12-08 and 2026-12-09); `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, judged FAITHFUL with it in the plan's round 1, 25a4d67abd); `plan.md`, its decisions D1 to D10.

**The order** (plan D1; the tooling before the pilot is the coordinating session's instruction of 2026-12-08, under spec FR-011): the tooling first, so the pilot lands passing the checks. T01, both layouts, first; T02, the summary, after T01 (they share `ident.rs`, and the card's check needs T01's layout); T03, the pilot, after T01 and T02; T04, 482's proposal, at any time. The rollout to the other 103 idents is no task here: it waits on the GM's review of the pilot and is a later amendment (spec Scope, FR-001). Amended 2026-12-09 (spec US5, plan D9, D10): T06, the check and the generated references file, then T07, the pilot revised (WAITS T06).

**Each task's kind and its queue line** (`make queue-add F=483 T=<id> KIND=<kind> ...`, written by the session): T01 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES=".claude/agents/process-drift.md .claude/agents/claims-triage.md"`; T02 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES="Makefile" WAITS="T01"`; T03 `KIND=fix FILES="docs/process/COORDINATOR_ONLY_ORCHESTRATES rust/guard/src/guards/coordinator_hooks.rs docs/gm-rulings.md" WAITS="T01 T02"`; T04 `KIND=fix FILES="specs/483-process-ident-format"`.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T09 refs.json goes stale on a change outside its ident (483 T07, plan D10): its named_by list moves whenever a file starts or stops naming the ident (26 files for COORDINATOR_ONLY_ORCHESTRATES on 2026-12-09, 14 under specs/483-*), so a coordinator's file-staged commit or another builder's doc edit makes check process-idents refuse that ident, which --delta (process_idents.rs named()) charges to no one's delta; and branches regenerating it conflict on the one file at the hand-in - before the rollout to 106 idents, decide whether named_by stays stored, the refusal names the file that moved it, or the hand-in regenerates refs.json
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
- [ ] T29 [kind: docs/tooling] before the roll-out (the GM, 2026-12-12): the three capture rules written into docs/process/process-format.md and the process-format agent - every change to a rule's behavior adds a history entry (483 T19 enforces it), each entry's reasons taken from its named source (the pilot's Q9 drift), every rule has a scenario the quiz can test - and the pilot's two quiz gaps closed from their sources: Q7 (why the first amendment agent only drafted: a subagent cannot dispatch) and Q10 (the scratchpad rule covers any Claude scratchpad: a handover is often an earlier session's)
      research: rendering
- [ ] T30 [kind: mechanism/tooling] the history quiz becomes the decision quiz (the GM, 2026-12-12: 'a quiz which determines whether or not our process decision conveys enough information about the process decision and its associated rules to not be misunderstood'): renamed (make decision-quiz), its question-writer told to write about half scenario questions that test the rules themselves (given a situation, what the guard does, which escape, what to do instead) and half history, a run naming its readers so a rerun uses the reader and grader alone (483 T28 folded in), and the pilot's quiz rerun with scenario questions added until no answer is confidently wrong
      research: rendering
- [ ] T31 [kind: docs/tooling] process-format's new ground measured, then its stopping rule (the GM, 2026-12-12: 'how much new ground was it finding after the first round or two?'): for each finding of its four runs on the pilot (12, 16, 5, 10; bundles under /diagram/.git/l7r-process-format/2026121*), classify it as old text an earlier run already saw, text a fix introduced, a file new to the bundle, or a finer reading of a fixed finding - by its quoted WORDS against each earlier run's bundle; then write the stopping rule from the figures (e.g. at most two fix rounds per ident, a third run's findings on text earlier runs saw go to the round arbiter) into process-format.md and the agent
      research: rendering
- [ ] GM review (make gm-reviewed F=483) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
