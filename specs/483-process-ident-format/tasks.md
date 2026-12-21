# Tasks - feature 483, the process ident directory's format: one pilot ident for the GM's review, and the summary on each citation

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07, 2026-12-08 and 2026-12-09); `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, judged FAITHFUL with it in the plan's round 1, 25a4d67abd); `plan.md`, its decisions D1 to D10.

**The order** (plan D1; the tooling before the pilot is the coordinating session's instruction of 2026-12-08, under spec FR-011): the tooling first, so the pilot lands passing the checks. T01, both layouts, first; T02, the summary, after T01 (they share `ident.rs`, and the card's check needs T01's layout); T03, the pilot, after T01 and T02; T04, 482's proposal, at any time. The rollout to the other 103 idents is no task here: it waits on the GM's review of the pilot and is a later amendment (spec Scope, FR-001). Amended 2026-12-09 (spec US5, plan D9, D10): T06, the check and the generated references file, then T07, the pilot revised (WAITS T06).

**Each task's kind and its queue line** (`make queue-add F=483 T=<id> KIND=<kind> ...`, written by the session): T01 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES=".claude/agents/process-drift.md .claude/agents/claims-triage.md"`; T02 `KIND=fix CRATE="rust/gate/crates/checks rust/gate/crates/claims" FILES="Makefile" WAITS="T01"`; T03 `KIND=fix FILES="docs/process/COORDINATOR_ONLY_ORCHESTRATES rust/guard/src/guards/coordinator_hooks.rs docs/gm-rulings.md" WAITS="T01 T02"`; T04 `KIND=fix FILES="specs/483-process-ident-format"`.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T19 [kind: mechanism/tooling] with the roll-out (the GM, 2026-12-12, 477 request.md): a change to a guard's or tool's behavior is written into its process decision, enforced - a new or changed exit, refusal or setting in tooling cites DECISION.rule (never a bare ident) for a new-layout ident, so check-process-idents refuses it until the rule exists in that decision's CLAUDE.md; and builder-done or the plan review asks, of a delta that adds or changes such an exit, which rule it adds or changes, naming the decision's files as owed in the same hand-in
      research: rendering
- [ ] T36 [kind: local/tooling] the pilot's decision quiz rerun with scenario questions (T30's last part, FR-031, SC-019; agent dispatches a builder may not make): make decision-quiz IDENT=COORDINATOR_ONLY_ORCHESTRATES asks the question-writer for about 14 scenario questions (at least 10, from Q15) beside the 14 history ones, then a reader-alone run (READERS=reader) and the grader; each confidently wrong answer: the pilot's files edited from the key's named source, make process-refs, a rerun, until the summary's bar reads PASS
      research: rendering
- [ ] T53 [kind: local/tooling] the next single-decision trial (the GM, 2026-12-12): after 485 T01-T04 land, convert ONE new process decision with 485's conversion procedure (its source notes, cheap checks first, process-format, the quiz sample), measure wall clock by phase against 483 T33's 50.5 min, and report to the GM before any batch of five
      research: rendering
- [ ] T65 [kind: mechanism/tooling] COORDINATOR_ONLY_ORCHESTRATES: the guard records a COORDINATOR_EDIT_OK as escaped whether or not any rule held the write - 80 of the 215 own-record escapes of 2026-12-12..21 wrote only already-kept files (28) or no tracked file (52: git add, make targets, scratch; 483 T64's transcript replay) - record a token that passed nothing held apart (or say so to the session) and have make guard-log count only escapes that passed a held write, rust/guard/session/src/guards/coordinator_hooks.rs
      research: rendering
- [ ] T67 [kind: local/tooling] the test the_list_is_the_makefile_s (rust/guard/session/src/guards/builder_confine_hooks/tests/light.rs) is red on staging bf93bb72bc: BUILDS lists comment-form-fix, which the test's reading of the Makefile no longer finds as a build (Makefile:1943, its recipe a gate call) - the list or the reading made to agree; seen red in 483 T63's make builder-checks CRATE=rust/guard/session, 2026-12-21
      research: rendering
- [ ] GM review (make gm-reviewed F=483) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
