# Tasks - feature 483, the process ident directory's format: one pilot ident for the GM's review, and the summary on each citation

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07, 2026-12-08 and 2026-12-09); `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, judged FAITHFUL with it in the plan's round 1, 25a4d67abd); `plan.md`, its decisions D1 to D10.

**The order** (plan D1; the tooling before the pilot is the coordinating session's instruction of 2026-12-08, under spec FR-011): the tooling first, so the pilot lands passing the checks. T01, both layouts, first; T02, the summary, after T01 (they share `ident.rs`, and the card's check needs T01's layout); T03, the pilot, after T01 and T02; T04, 482's proposal, at any time. The rollout to the other 103 idents is no task here: it waits on the GM's review of the pilot and is a later amendment (spec Scope, FR-001). Amended 2026-12-09 (spec US5, plan D9, D10): T06, the check and the generated references file, then T07, the pilot revised (WAITS T06).

**Each task's kind and its queue line** (`make queue-add F=483 T=<id> KIND=<kind> ...`, written by the session): T01 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES=".claude/agents/process-drift.md .claude/agents/claims-triage.md"`; T02 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES="Makefile" WAITS="T01"`; T03 `KIND=fix FILES="docs/process/COORDINATOR_ONLY_ORCHESTRATES rust/guard/src/guards/coordinator_hooks.rs docs/gm-rulings.md" WAITS="T01 T02"`; T04 `KIND=fix FILES="specs/483-process-ident-format"`.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T13 FOLDED INTO T14 (its two checks are on T14's list; 2026-12-11) - [kind: local/tooling] with the roll-out (the GM, 2026-12-11, 483 request.md): escape tokens and idents kept apart - an escape is always written as a backticked literal token, and check-process-idents refuses an ident name ending in _OK (every escape ends so, no ident of 106 does); the roll-out's checklist in pilot.md gains the line
      research: rendering
- [ ] T19 [kind: mechanism/tooling] with the roll-out (the GM, 2026-12-12, 477 request.md): a change to a guard's or tool's behavior is written into its process decision, enforced - a new or changed exit, refusal or setting in tooling cites DECISION.rule (never a bare ident) for a new-layout ident, so check-process-idents refuses it until the rule exists in that decision's CLAUDE.md; and builder-done or the plan review asks, of a delta that adds or changes such an exit, which rule it adds or changes, naming the decision's files as owed in the same hand-in
      research: rendering
- [ ] T36 [kind: local/tooling] the pilot's decision quiz rerun with scenario questions (T30's last part, FR-031, SC-019; agent dispatches a builder may not make): make decision-quiz IDENT=COORDINATOR_ONLY_ORCHESTRATES asks the question-writer for about 14 scenario questions (at least 10, from Q15) beside the 14 history ones, then a reader-alone run (READERS=reader) and the grader; each confidently wrong answer: the pilot's files edited from the key's named source, make process-refs, a rerun, until the summary's bar reads PASS
      research: rendering
- [ ] T53 [kind: local/tooling] the next single-decision trial (the GM, 2026-12-12): after 485 T01-T04 land, convert ONE new process decision with 485's conversion procedure (its source notes, cheap checks first, process-format, the quiz sample), measure wall clock by phase against 483 T33's 50.5 min, and report to the GM before any batch of five
      research: rendering
- [ ] T63 [kind: structural/tooling] COORDINATOR_ONLY_ORCHESTRATES: the carries the tooling itself sends the coordinator to take CARRY_HERE_OK - 59 of the 462 escapes of 2026-12-12..21 a merge a tool's stop names (file-staged, sync-in, procedure-take), 39 a fast-forward or a tree brought to a tip, and 37 COORDINATOR_EDIT_OK repairs of those merges' conflicts (483 T10's run, measurements/results/2026-12-21T10-37-27Z/): give each its own pass in coordinator_hooks.rs so the escape count measures misuse again
      research: rendering
- [ ] T66 [kind: mechanism/tooling] the guard log's other readers still see only today since the host's nightly claude-tidy packs each past UTC day into ~/.claude/guard-log/archive/<day>.tar.gz (T62 taught make guard-log alone, measure_session's guard_log/archive.rs): make audit (rust/gate/crates/measure/src/measure/audit.rs, audit/runs.rs), measure tool-yield and fix-yield (measure_session's tool_yield.rs, tool_yield/records.rs, fix_yield.rs), stepback_bundle.rs, pages' escape_log.rs and checks' tool_signals.rs read the live directory only (4,507 entries on 2026-12-21 at 10:37Z against 172,439 archived over 30 days): read archive.rs's rows, or move it to core for them
      research: rendering
- [ ] T65 [kind: mechanism/tooling] COORDINATOR_ONLY_ORCHESTRATES: the guard records a COORDINATOR_EDIT_OK as escaped whether or not any rule held the write - 80 of the 215 own-record escapes of 2026-12-12..21 wrote only already-kept files (28) or no tracked file (52: git add, make targets, scratch; 483 T64's transcript replay) - record a token that passed nothing held apart (or say so to the session) and have make guard-log count only escapes that passed a held write, rust/guard/session/src/guards/coordinator_hooks.rs
      research: rendering
- [ ] GM review (make gm-reviewed F=483) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
