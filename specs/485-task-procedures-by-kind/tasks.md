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
- [ ] T22 [kind: mechanism/tooling] a PROCESS: citation written mid-line in a comment (derived_quick.rs:67 '/// THE ENGINE CHECK LAST (477 T409; PROCESS: `GATE_PREFLIGHT_FIRST.quick_engine_last` ...', Makefile:1546 '# THE CHEAP CHECKS FIRST (477 T409; PROCESS: GATE_PREFLIGHT_FIRST.quick_engine_last)') is no process claim - make claims-triage KIND=process read 265 claims on 2026-12-13 and GATE_PREFLIGHT_FIRST's one was preflight.rs's (file) claim; rule whether such a mention is a citation (claims/process/cite.rs's forms) and either read it or have check process-idents refuse it (found by 485 T21)
      research: rendering
- [ ] T28 [kind: local/tooling] the conversion procedure's close-out never judges the citations a trial ADDS: make claims-triage KIND=process covers only claims whose decision text moved (NONE for 485 T24), while make claims-owed KIND=process lists 295 'new' process claims owing process-drift repo-wide, 18 of them GATE_PREFLIGHT_FIRST's from T24 (Makefile 6, preflight.rs 8, derived_quick.rs 2, gate_write_hooks.rs 1, the procedure 1); and claims-bundle KIND=process UNITS= cannot select them, the keys holding spaces and a Makefile recipe's comment text ('Makefile::done:          ## [tests] tier 3, ...'), refused as 'no such process claim' - the close-out runs process-drift on the ident's new citations (a UNITS= or IDENT= that selects them), and a Makefile citation's key is its target name alone
      research: rendering
- [ ] T30 [kind: docs/tooling] plan D6 (specs/485-task-procedures-by-kind/plan/decisions-01-d1-to-d7.md) still says procedure-close's FORMAT passes on a round arbiter's ruling of accept; since 485 T29 it takes any of continue, accept, process-fault on the format trigger (procedure/close.rs RULINGS, docs/process/process-format.md old_text_to_arbiter) - amend D6 to the stopping rule's three rulings (T29's plan review note 2, 2026-12-15)
      research: rendering
- [ ] T25 [kind: docs/tooling] the gate-write guard's refusal (rust/guard/src/guards/gate_write_hooks.rs, its escape GATE_WRITE_OK) is recorded by no process ident - GATE_WRITE_OK appears nowhere under docs/process; 485 T24 cited only its unseen() to GATE_PREFLIGHT_FIRST.unseen_changes; decide its owner (a rule of GATE_PREFLIGHT_FIRST beside tree_still, or an ident of its own) and cite the guard's module
      research: rendering
- [ ] T26 [kind: mechanism/tooling] citation readers disagree on file kinds: claims cite.rs's form() reads .rs, .md, .sh/.bash/.toml/.mk and Makefile but no .py, .yml or .yaml, and its CITED roots leave out .claude/skills, while the conversion procedure's site step and plan/procedure/close/scope.rs's opener (485 T23) accept # in Python, TOML and YAML - a citation written there passes the close-out's scope yet is read by no check process-idents, refs.json or process claim; align cite.rs with the procedure or narrow the procedure (found by 485 T24)
      research: rendering
- [ ] T27 [kind: mechanism/tooling] a procedure task cannot hand in: make builder-done's tick refuses 485 T24 (procedure process-decision-conversion) 'its close-out is unrecorded - run the close-out ... then make procedure-close', yet the procedure says the builder hands in once its source notes are written and the close-out is the session's after the hand-in (its dispatches ones a builder may not make); the hand-in should commit to the task branch and leave the tick to wait on make procedure-close (rust/gate/crates/task builder_done, the tick's procedure check, 485 T04) - found 2026-12-15 by 485 T24, its tree b5 held
      research: rendering
- [ ] T34 [kind: local/tooling] NO_POLLING's no_poll_hooks/waiter.rs backgrounds a foreground make wait-for / make owe WHEN=<condition> (477 T397) and no card rule names it (process-format behavior_named): 485 T33 cited it ident-level alone (waiter.rs backgrounded, Makefile wait-for) - name it on docs/process/NO_POLLING/CLAUDE.md with a history.md entry, or rule it another ident's, and cite the two sites by that rule
      research: rendering
- [ ] T35 [kind: docs/tooling] WAIT_BOUNDED_BY_PRODUCER (unconverted, decision.md) records NO_POLLING's rules a second time: its guards table's 'no polling.' row states busy_waits, patterns_bracketed, make_waits_scoped, escape_still_corrects and file_waits (the five-step condition, the foreground backgrounded), which NO_POLLING owns since 483 T33's split (producer_elsewhere) - its conversion keeps the proof of life, the ceiling and the self-match refusal and points to docs/process/NO_POLLING/ for the rest; 485 T33 cited both idents, NO_POLLING first, at 7 sites (shared/src/wait.rs 4, no_poll_hooks.rs judge, file_wait, bracket_self_match; tree/src/lock.rs own_make)
      research: rendering
- [ ] T36 [kind: docs/tooling] builder_confine_hooks/sleep.rs's refusal of a builder's fixed sleep while its plan review is unanswered (477 T413, REVIEW_SLEEP_OK) is owned by no process ident: not NO_POLLING's (its card's rules read loops, sleep forms and patterns, not a lone sleep), found by 485 T33's site search - rule an owner (a NO_POLLING rule, or the plan review's ident) and cite sleep.rs
      research: rendering
- [ ] T37 [kind: docs/tooling] the conversion procedure's citation step (docs/process/procedures/process-decision-conversion.md, list every SITE) says nothing of a guard-protected file: 485 T33's citation writes to rust/guard/src/guards/, rust/guard/shared/, the Makefile and CLAUDE.md were refused twice as a GUARD FILE written from a shell (GUARD_EDIT_OK trailing comment or make guard-edit + Edit) - name the marker, and the hand-in's GUARD=, in the step
      research: rendering
- [ ] T38 [kind: docs/tooling] the conversion procedure's citation step leaves three site cases unruled, met by 485 T33 (NO_POLLING): (a) a pointer rule (NO_POLLING.producer_elsewhere names WAIT_BOUNDED_BY_PRODUCER's proof of life, ceiling and self-match refusal) - T33 cited those 5 sites owner first, then the pointer rule; (b) a behavior no card rule names (no_poll_hooks/waiter.rs, 477 T397) - T33 cited the ident alone and filed T34; (c) the root CLAUDE.md as an instructing site - T33 cited line 87 (+136 bytes on every launch) - rule each in the step
      research: rendering
- [ ] T39 [kind: local/tooling] [procedure: process-decision-conversion] citation trial 3 of 5 (the GM's gate, 2026-12-13): `COORDINATOR_KEPT_AWAKE` run through the conversion procedure's citation step with trials 1-2's lessons (485 T32, T37, T38) - process-format on the decision first where it has not passed since its conversion (T32 (b)), then its rules' sites listed and cited, duplicates noted; MEASURED: wall-clock minutes, tokens, sites found, sites missed, duplicates, and each procedure change the run shows is needed (filed for the session, per T32 (c)); results to the GM with trials 1-5
      research: rendering
