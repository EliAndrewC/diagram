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
- [ ] T13 [kind: local/tooling] with the roll-out (the GM, 2026-12-11, 483 request.md): escape tokens and idents kept apart - an escape is always written as a backticked literal token, and check-process-idents refuses an ident name ending in _OK (every escape ends so, no ident of 106 does); the roll-out's checklist in pilot.md gains the line
      research: rendering
- [ ] T14 [kind: mechanism/tooling] before the roll-out (the GM, 2026-12-11, 483 request.md): every format standard the GM set in his pilot reviews (2026-12-09, -10, -11) written once as named rules in one standards file, and checked on every new or changed ident directory - the mechanical ones by check-process-idents (no title heading, no standard-file index, history entries as bold-labelled bullets with Measurements inside, no task or feature ids in why.md, named lowercase rules unique within a decision and cited DECISION.rule outside it, escapes backticked and no ident ending _OK, refs.json generated, no clone-era wording), the judged ones by a new adversarial agent process-format (its own definition, never the author: no always-true lines or reasons, why.md's reasons particular to its ident and reasons first, reopen thresholds as per-task rates not per day, a scope paragraph backed by a named rule, nothing duplicated across CLAUDE.md, why.md, history.md and refs.json); its verdicts recorded like record-format's; run as a check-wave over the roll-out's 106 idents
      research: rendering
