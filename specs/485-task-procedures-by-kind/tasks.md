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

- [ ] T02 [kind: mechanism/tooling] the procedure tag (plan D1, D2; spec US1 scenarios 1-3, FR-001, FR-003): l7r_shared::procedure reads a task line's [procedure: <name>] and checks each docs/process/procedures/*.md for its three parts and its replaces: line (make quick runs it); make task-add PROCEDURE=<name> writes the tag, accepting a name with a file or on US3's list with none (that task runs the default), refusing a name with neither; make queue-add copies it as procedure=<name>, refusing a PROCEDURE= that differs; HELD: rust/guard/shared/src, the Makefile
      research: rendering
- [ ] T04 [kind: structural/tooling] the gates ask the close-out, and make procedure-close records it (plan D5, D6, D7; spec US1 scenarios 4-5, FR-004, FR-005, SC-001, SC-002): the plan crate's status.rs judges a procedure task's review owed on its close-out record, so plan decided, plan-gate.sh (the push, the landing's cheap checks), the tick, plan-delta and the landing's first pass ask it; the builder-stop hold and the hand-in quiet for it; make decide prints the close-out; make procedure-close checks FORMAT, QUIZ (the conversion-quiz-every knob), TRIAGE and the diff held to the declared scope (comment lines only outside the ident's directory), then writes the row; the tier's batched review leaves out every procedure task; changes `PLAN_REVIEWED_BEFORE_TICK.tick_held`, changes `PLAN_REVIEWED_BEFORE_TICK.push_held`, changes `PLAN_REVIEWED_BEFORE_TICK.reviewer_records`; HELD: rust/guard/src, the Makefile
      research: rendering
- [ ] T05 [kind: docs/tooling] the kinds listed and read against the categories the project has, put to the GM (plan D7, D8; spec US3, FR-007, SC-005): docs/process/procedures/CLAUDE.md lists process-decision conversion and the research, implementation, tooling and documentation kinds (each runs the default until its amendment), with a reading of how they relate to 477 T343's change kinds and the brief's KIND, the case behind each; one GM question carries it and D7's: whether a passed 483 FR-035 trial sets conversion-quiz-every to 0
      research: rendering
- [ ] T06 [kind: local/tooling] 483's next single-decision trial measured under the conversion kind (spec SC-004): its wall clock and phase breakdown from its transcripts and the event log, as 483 T33's were, read beside T33's in request.md and reported to the GM, no target set; waits on that trial's landing
      research: rendering
- [ ] T07 [kind: local/tooling] the brief's procedure tag read by T02's l7r_shared::procedure: rust/gate/crates/task/src/builder_brief/procedure.rs's own tag() and three-part parse (485 T03, written while T02 built beside it) switched to T02's reader once both land, one reader of the tag and the file
      research: rendering
- [ ] T10 [kind: local/tooling] 485 T03's opening check (rust/gate/crates/task/src/builder_brief/procedure.rs) accepts any file under specs/<feature>/ for a conversion; narrow it to the record paths the amended D4 names (the ident directory and the conversion's own records), red-first
      research: rendering
- [ ] T08 [kind: docs/tooling] rust/gate/crates/checks/CLAUDE.md (19,875 bytes) and rust/gate/crates/task/CLAUDE.md (19,734 bytes) stand within 300 bytes of the 20,000-byte md-size bar, so 485 T02 could add no row for check procedures (checks/procedures.rs), task_add/procedure.rs or builder_queue/procedure.rs: split each by whole lines into a second part as rust/guard/guide/05-shared-more.md was, and add those three rows (observed 2026-12-12, method: wc -c)
      research: rendering
- [ ] T09 [kind: local/tooling] rust/guard/src/guards/escalation_hooks/owed/wait_tests.rs:91 a_wait_whose_condition_comes_to_hold_while_it_sleeps_says_so_without_already failed once under 485 T02's builder-checks dependents run (left 1, right 0: the ref did not hold within the 1 s L7R_WAIT_FOR_CEILING_S) and passed alone (6 of 6) - a timing flake under load; raise the test's ceiling or drive the condition without wall-clock sleep (observed 2026-12-12, method: /diagram/.git/l7r-events/rust-failed/1797109990-rust-guard-3773829.txt and a rerun)
      research: rendering
- [ ] T11 [kind: local/tooling] the knob conversion-quiz-every (plan D7) built in l7r_shared::tiers::KNOBS with its PROCESS: citation, make procedure-close reading it: QUIZ=unsampled allowed where the knob is past 1 and one of the last <knob - 1> conversions recorded under the kind was quizzed; 485 T04 refuses unsampled always (the knob's value 1, the trial's), rust/gate/crates/plan/src/plan/procedure/close.rs
      research: rendering
- [ ] T12 [kind: local/tooling] past review-tier builder the tier's batched review (make tier-review DO=bundle, rust/gate/crates/reviews tier_review) leaves out every task whose procedure replaces the plan review, and tier_review_owed_for (the push) holds an unrecorded one (plan D5); 485 T04 built it at review-tier builder alone, the setting since 477 T290 (docs/settings/switches.json)
      research: rendering
- [ ] T13 [kind: local/tooling] make procedure-close's FORMAT= passes only a 0-finding verdict on the ident's newest bundle or an arbiter accept, so a third process-format run whose findings are all new ground, fixed with no further run (process-format.md's new_ground_fixed), cannot be recorded: take the third run's verdict with its findings classed fixed (rust/gate/crates/plan/src/plan/procedure/close.rs format_refusal)
      research: rendering
- [ ] T14 [kind: local/tooling] 485 T04's close-out scope check (rust/gate/crates/plan/src/plan/procedure/close/scope.rs, Scope::by_path) keeps its own inline list of a conversion's records; switch it to l7r_shared::procedure::conversion_records, which 485 T10's opening check (rust/gate/crates/task/src/builder_brief/procedure.rs) reads, so the two hold one list (T04 is on staging only, not at T10's develop base)
      research: rendering
- [ ] T15 [kind: mechanism/tooling] a conversion's own records (l7r_shared::procedure::conversion_records, 485 T10; scope.rs's by_path, T04) name specs/<feature>/tasks.md and plan.md alone, but make task-add's roll-over (task_add.rs rolled, 477 T328/T330) writes the filing into specs/<feature>/plan/<nn>-*.md and tasks/ parts - a conversion's filing that rolls over is refused by the close-out's scope check; decide whether the parts are records (plan D4/D6 amendment)
      research: rendering
