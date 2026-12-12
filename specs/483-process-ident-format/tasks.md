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
- [ ] T17 [kind: local/tooling] refs.json's rules field is derived like named_by and still compared, so a batch's other changes stale it (2026-12-11: lane-400 ejected 483 T15 as r456, 'refs.json is stale, its rules differing from what the files say now'; 483 T12 took only named_by out) - take every field computed from other files out of the staleness comparison (rules too), computing it from the tree where read; a test per derived field
      research: rendering
- [ ] T18 [kind: local/tooling] the history quiz's question-writer, reader and grader defined as agent types (.claude/agents/), each with its tools and model, so make history-quiz's bundle dispatches them typed rather than as general-purpose (filed by 483 T16's build half, 2026-12-11)
      research: rendering
- [ ] T19 [kind: mechanism/tooling] with the roll-out (the GM, 2026-12-12, 477 request.md): a change to a guard's or tool's behavior is written into its process decision, enforced - a new or changed exit, refusal or setting in tooling cites DECISION.rule (never a bare ident) for a new-layout ident, so check-process-idents refuses it until the rule exists in that decision's CLAUDE.md; and builder-done or the plan review asks, of a delta that adds or changes such an exit, which rule it adds or changes, naming the decision's files as owed in the same hand-in
      research: rendering
- [ ] T20 [kind: local/tooling] after 477 T384: run plan-split on 483 so the five decisions (D1, D3, D4, D7, D8) move from plan-decisions-done.md into T384's decisions part, then delete plan-decisions-done.md and the pointer line (round arbiter ask:plan-483-size-deadlock: the temporary measure's only undo)
      research: rendering
- [ ] T21 [kind: local/tooling] a new agent definition (.claude/agents/process-format.md, 483 T14) is not dispatchable by its type in the running coordinating session - agent types load at session start - so its first run went out as general-purpose reading the definition (2026-12-12); make builder-done or the landing say a new agent definition needs a session restart to dispatch by type, and the brief or bundle line print the general-purpose fallback
      research: rendering
- [ ] T24 [kind: docs/tooling] the pilot's 5 remaining process-format findings (third run 2026-12-12, bundle /diagram/.git/l7r-process-format/20261212T055225Z; 12, then 16, then 5): history.md's 477 T309 entry Taken states the action not the choice (code_writes holds against an arbiter's ruling); 461 T255's log-scripts entry has no Rejected bullets for its two options; ident.json's triggers line is always-true (name this ident's own: the escapes above 10% of the last 50 landed tasks, or a held file written unseen); why.md git_discards holds an event (move to 461 T260's entry as a Rejected bullet); why.md escapes_separate repeats the card's rule text (cut) - then the session reruns process-format to HOLDS
      research: rendering
- [ ] T25 [kind: local/tooling] make quick red on md-size since 159503c5b7 (the pilot's first history quiz run): docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/quiz/questions.md 22,678 bytes and quiz/2026-12-12T05-37-51Z/answers-full-source.md 20,629, over the 20,000-byte bar; make history-quiz writes and rereads both, so a hand split would break it - make history-quiz splits its own outputs (or md-size exempts a quiz run's files), observed 2026-12-12 by make -k _quick in 483 T24's tree, every other quick check clean
      research: rendering
- [ ] GM review (make gm-reviewed F=483) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
