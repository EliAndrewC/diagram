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

- [ ] T01 [kind: docs/tooling] the process-decision-conversion procedure file, docs/process/procedures/process-decision-conversion.md (plan D2, D9; spec US2 scenarios 1-3, FR-005): its opening check (the declared scope, process-format.md read), its working checklist (source notes, cheap checks first, reasons from named sources, each with its pitfall) and its close-out (process-format under its stopping rule, the quiz on D7's sample, the process claims triage, make procedure-close), replaces: plan review
      research: rendering
- [ ] T02 [kind: mechanism/tooling] the procedure tag (plan D1, D2; spec US1 scenarios 1-3, FR-001, FR-003): l7r_shared::procedure reads a task line's [procedure: <name>] and checks each docs/process/procedures/*.md for its three parts and its replaces: line (make quick runs it); make task-add PROCEDURE=<name> writes the tag, accepting a name with a file or on US3's list with none (that task runs the default), refusing a name with neither; make queue-add copies it as procedure=<name>, refusing a PROCEDURE= that differs; HELD: rust/guard/shared/src, the Makefile
      research: rendering
- [ ] T03 [kind: mechanism/tooling] the brief carries the procedure, after its opening check (plan D3, D4; spec US1 scenario 3, US2 scenarios 1 and 5, FR-003, FR-006, SC-001, SC-003): make builder-brief prints a tagged task's procedure in place of its plan-section, make decide and plan-review lines, after the conversion's opening check (one ident in backticks, each files= path under docs/process/<IDENT>/, citing it, or the feature's specs/ files) refuses or passes, before the tree is taken; a default task's block still carries its plan-section, make decide and plan-review lines and today's STOP POINT, and no procedure text; common.md gains THE PROCEDURE
      research: rendering
- [ ] T04 [kind: structural/tooling] the gates ask the close-out, and make procedure-close records it (plan D5, D6, D7; spec US1 scenarios 4-5, FR-004, FR-005, SC-001, SC-002): the plan crate's status.rs judges a procedure task's review owed on its close-out record, so plan decided, plan-gate.sh (the push, the landing's cheap checks), the tick, plan-delta and the landing's first pass ask it; the builder-stop hold and the hand-in quiet for it; make decide prints the close-out; make procedure-close checks FORMAT, QUIZ (the conversion-quiz-every knob), TRIAGE and the diff held to the declared scope (comment lines only outside the ident's directory), then writes the row; the tier's batched review leaves out every procedure task; changes `PLAN_REVIEWED_BEFORE_TICK.tick_held`, changes `PLAN_REVIEWED_BEFORE_TICK.push_held`, changes `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`; HELD: rust/guard/src, the Makefile
      research: rendering
- [ ] T05 [kind: docs/tooling] the kinds listed and read against the categories the project has, put to the GM (plan D7, D8; spec US3, FR-007, SC-005): docs/process/procedures/CLAUDE.md lists process-decision conversion and the research, implementation, tooling and documentation kinds (each runs the default until its amendment), with a reading of how they relate to 477 T343's change kinds and the brief's KIND, the case behind each; one GM question carries it and D7's: whether a passed 483 FR-035 trial sets conversion-quiz-every to 0
      research: rendering
- [ ] T06 [kind: local/tooling] 483's next single-decision trial measured under the conversion kind (spec SC-004): its wall clock and phase breakdown from its transcripts and the event log, as 483 T33's were, read beside T33's in request.md and reported to the GM, no target set; waits on that trial's landing
      research: rendering
- [ ] T10 [kind: local/tooling] 485 T03's opening check (rust/gate/crates/task/src/builder_brief/procedure.rs) accepts any file under specs/<feature>/ for a conversion; narrow it to the record paths the amended D4 names (the ident directory and the conversion's own records), red-first
      research: rendering
