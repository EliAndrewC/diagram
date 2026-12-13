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
- [ ] T19 [kind: mechanism/tooling] with the roll-out (the GM, 2026-12-12, 477 request.md): a change to a guard's or tool's behavior is written into its process decision, enforced - a new or changed exit, refusal or setting in tooling cites DECISION.rule (never a bare ident) for a new-layout ident, so check-process-idents refuses it until the rule exists in that decision's CLAUDE.md; and builder-done or the plan review asks, of a delta that adds or changes such an exit, which rule it adds or changes, naming the decision's files as owed in the same hand-in
      research: rendering
- [ ] T28 FOLDED INTO T30 (2026-12-12) - [kind: local/tooling] make history-quiz demands all three readers on every run, against T16's own cost rule (the GM's 2026-12-11 limits: the full-source control on the pilot only; a rerun reuses the stored questions with the reader and grader only) - 2026-12-12's rerun after 483 T23 was graded by hand outside the tool; let a run name its readers (READERS=reader) and grade what it has
      research: rendering
- [ ] T35 [kind: local/tooling] make file-staged regenerates an ident's refs.json from the clone's working tree (483 T32, rust/gate/crates/land/src/land/process_refs.rs filed, checks' process_idents/refs/refresh.rs): another agent's uncommitted or untracked draft in that ident's own directory, or an untracked file its own files name, enters the committed names list, so staging's check process-idents refuses the ident stale once filed - skip (and say) an ident whose directory holds a change the filing does not commit, or regenerate in the tree 477 T355's by-ref filing takes the commits from
      research: rendering
- [ ] T36 [kind: local/tooling] the pilot's decision quiz rerun with scenario questions (T30's last part, FR-031, SC-019; agent dispatches a builder may not make): make decision-quiz IDENT=COORDINATOR_ONLY_ORCHESTRATES asks the question-writer for about 14 scenario questions (at least 10, from Q15) beside the 14 history ones, then a reader-alone run (READERS=reader) and the grader; each confidently wrong answer: the pilot's files edited from the key's named source, make process-refs, a rerun, until the summary's bar reads PASS
      research: rendering
- [ ] T51 [kind: local/tooling] review-tier staged-to-develop may owe no review anywhere: the only code that asks the tier review, rust/gate/crates/lane/src/runner/run/snapshot/review.rs asked_here, asks it at develop-to-main alone (read 2026-12-12), while a builder past the builder tier writes no plan section (common.md REVIEW TIER) - confirm whether a staged-to-develop review runs at the check batch; if none, wire it or refuse the value; raised by 483 T47's plan review (PLAN_REVIEWED_BEFORE_TICK why.md calls the push's exclusion unexplained)
      research: rendering
- [ ] T50 [kind: docs/tooling] 477 T398's watchdog.rs doc (rust/gate/crates/lane/src/watchdog.rs lines 3, 29, 36) quotes 'every minute' and '30-60 s' as the GM's 2026-12-12 words, but they are the session's relay in T398's brief, not in 477's request.md (which holds 'every five minutes'); reword as relayed by the session, or record the GM's words if he confirms them (found by 483 T48)
      research: rendering
- [ ] T53 [kind: local/tooling] the next single-decision trial (the GM, 2026-12-12): after 485 T01-T04 land, convert ONE new process decision with 485's conversion procedure (its source notes, cheap checks first, process-format, the quiz sample), measure wall clock by phase against 483 T33's 50.5 min, and report to the GM before any batch of five
      research: rendering
- [ ] T54 [kind: mechanism/tooling] make tick's wording-only check (rust/gate/crates/task/src/wording.rs changed_in_what_runs) reads every non-merge commit on HEAD since the task's make task-start (git rev-list --since), so in a lane batch a started wording-only task is refused for any other task's hand-in committed after its start; read the task's own hand-in commit (its done line on the pool log) in place of the window (seen 2026-12-12 by 483 T49, reading the code)
      research: rendering
- [ ] T55 [kind: structural/tooling] Wire a staged-to-develop tier review into the correctness tier's check batch (rust/gate/crates/lane/src/runner/check.rs), as runner/run/snapshot/review.rs asks it at develop-to-main (owed line, gate beside, fix-up check, spent), plus plan.rs tier_review_owed_for's push refusal - then let review-tier take staged-to-develop again (refused by 483 T51: no tier asked its review)
      research: rendering
- [ ] T56 [kind: local/tooling] make arbiter-nit reads no words for a plan review's unit: nit_answers' nit_body (rust/gate/crates/arbiter/src/arbiter/fixes.rs) reads a modal: page or a spec-fidelity spec's spec*.md, so a plan round's accepted nit (round:spec-fidelity|plan:<slug>#<T>@<n>) is refused 'must hold NEW' after its edit; the section sits in plan.md or a plan/<nn>-<t>.md part (found by 483 T34, 2026-12-12)
      research: rendering
- [ ] T57 [kind: local/tooling] the pilot's stored decision-quiz questions (docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/quiz/questions*.md) may have been written by a question-writer that saw the pilot's CLAUDE.md card through the refs.json read 483 T41 closed (2026-12-12): decide whether its scenario questions are rewritten by a writer on the T41 bundle before a pass of them is read as evidence the card conveys the decision (raised by T41's plan review)
      research: rendering
- [ ] GM review (make gm-reviewed F=483) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
