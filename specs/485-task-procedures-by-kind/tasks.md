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

- [ ] T05 [kind: docs/tooling] the kinds listed and read against the categories the project has, put to the GM (plan D7, D8; spec US3, FR-007, SC-005): docs/process/procedures/CLAUDE.md lists process-decision conversion and the research, implementation, tooling and documentation kinds (each runs the default until its amendment), with a reading of how they relate to 477 T343's change kinds and the brief's KIND, the case behind each; one GM question carries it and D7's: whether a passed 483 FR-035 trial sets conversion-quiz-every to 0
      research: rendering
- [ ] T06 [kind: local/tooling] 483's next single-decision trial measured under the conversion kind (spec SC-004): its wall clock and phase breakdown from its transcripts and the event log, as 483 T33's were, read beside T33's in request.md and reported to the GM, no target set; waits on that trial's landing
      research: rendering
- [ ] T11 [kind: local/tooling] the knob conversion-quiz-every (plan D7) built in l7r_shared::tiers::KNOBS with its PROCESS: citation, make procedure-close reading it: QUIZ=unsampled allowed where the knob is past 1 and one of the last <knob - 1> conversions recorded under the kind was quizzed; 485 T04 refuses unsampled always (the knob's value 1, the trial's), rust/gate/crates/plan/src/plan/procedure/close.rs
      research: rendering
- [ ] T12 [kind: local/tooling] past review-tier builder the tier's batched review (make tier-review DO=bundle, rust/gate/crates/reviews tier_review) leaves out every task whose procedure replaces the plan review, and tier_review_owed_for (the push) holds an unrecorded one (plan D5); 485 T04 built it at review-tier builder alone, the setting since 477 T290 (docs/settings/switches.json)
      research: rendering
- [ ] T13 [kind: local/tooling] make procedure-close's FORMAT= passes only a 0-finding verdict on the ident's newest bundle or an arbiter accept, so a third process-format run whose findings are all new ground, fixed with no further run (process-format.md's new_ground_fixed), cannot be recorded: take the third run's verdict with its findings classed fixed (rust/gate/crates/plan/src/plan/procedure/close.rs format_refusal)
      research: rendering
- [ ] T18 [kind: local/tooling] a conversion task needs its queue entry's files= before its first brief, but neither make task-add PROCEDURE= nor the procedure file says so - the trial's first two briefs were each refused once (483 T59, 2026-12-13: no backticks, then no files=): make task-add PROCEDURE=process-decision-conversion writes the queue entry with files= (the ident's directory and the files citing it, found by git grep) when it files the task; fold into 485 T17 if it is built first
      research: rendering
- [ ] T19 [kind: local/tooling] the hand-in's repair rule (rust/gate/crates/land/src/land/hand_in/review_again.rs, 461 T136 rule iv) refuses a procedure task's repair whose plan section is the ejected change's unchanged ('owes its review again'), though a procedure task's section is a stub and the procedure's close-out stands for its review (483 T59, r488, 2026-12-13) - a procedure task's repair owes the procedure's close-out again, not a plan-section rewrite and review
      research: rendering
- [ ] T21 [kind: local/tooling] make procedure-close cannot close a conversion whose process claims owed no triage and whose hand-in ref is gone (483 T59, 2026-12-13): (1) T20's NONE reply's triage.json names no claim of the ident when none was owed, so procedure-close refuses it ('no triage.json beside it shows a claim of GATE_PREFLIGHT_FIRST') - the empty triage records the ident's citations it checked; (2) the close-out reads the task's hand-in diff from refs/l7r/done/<task> or a task/ branch, which a carry settles away (the session's carry of 7237f27e26 under ask:t59-r488-uncarried-done-ref) - read the diff from the landed or staged commits that carry the task instead
      research: rendering
- [ ] T22 [kind: mechanism/tooling] a PROCESS: citation written mid-line in a comment (derived_quick.rs:67 '/// THE ENGINE CHECK LAST (477 T409; PROCESS: `GATE_PREFLIGHT_FIRST.quick_engine_last` ...', Makefile:1546 '# THE CHEAP CHECKS FIRST (477 T409; PROCESS: GATE_PREFLIGHT_FIRST.quick_engine_last)') is no process claim - make claims-triage KIND=process read 265 claims on 2026-12-13 and GATE_PREFLIGHT_FIRST's one was preflight.rs's (file) claim; rule whether such a mention is a citation (claims/process/cite.rs's forms) and either read it or have check process-idents refuse it (found by 485 T21)
      research: rendering
