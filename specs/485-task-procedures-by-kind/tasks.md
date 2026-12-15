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
- [ ] T24 [kind: local/tooling] [procedure: process-decision-conversion] citation trial 1 of 5 (the GM's gate, 2026-12-13): `GATE_PREFLIGHT_FIRST` (already converted) run through the conversion procedure's site-list and citation step (T23) - its rules' sites listed and cited, duplicates noted; MEASURED: wall-clock minutes, tokens, sites found, sites missed, duplicates, and each procedure change the run shows is needed (written into the procedure in the same hand-in); the results go to the GM, who rules on the rollout after trials 1-5
      research: rendering
- [ ] T28 [kind: local/tooling] the conversion procedure's close-out never judges the citations a trial ADDS: make claims-triage KIND=process covers only claims whose decision text moved (NONE for 485 T24), while make claims-owed KIND=process lists 295 'new' process claims owing process-drift repo-wide, 18 of them GATE_PREFLIGHT_FIRST's from T24 (Makefile 6, preflight.rs 8, derived_quick.rs 2, gate_write_hooks.rs 1, the procedure 1); and claims-bundle KIND=process UNITS= cannot select them, the keys holding spaces and a Makefile recipe's comment text ('Makefile::done:          ## [tests] tier 3, ...'), refused as 'no such process claim' - the close-out runs process-drift on the ident's new citations (a UNITS= or IDENT= that selects them), and a Makefile citation's key is its target name alone
      research: rendering
- [ ] T30 [kind: docs/tooling] plan D6 (specs/485-task-procedures-by-kind/plan/decisions-01-d1-to-d7.md) still says procedure-close's FORMAT passes on a round arbiter's ruling of accept; since 485 T29 it takes any of continue, accept, process-fault on the format trigger (procedure/close.rs RULINGS, docs/process/process-format.md old_text_to_arbiter) - amend D6 to the stopping rule's three rulings (T29's plan review note 2, 2026-12-15)
      research: rendering
- [ ] T31 [kind: local/tooling] make procedure-close cannot take a round arbiter's accept of a close-out's scope: 485 T24's close-out (ask:t24-procedure-close, accept, its waiver naming exactly the staged files) stays refused because procedure/close/scope.rs's commits_of counts every commit whose subject matches '^485 T24' as the task's own, so the session's filing '485 T24 (citation trial 1): the conversion procedure's 3 citation-form changes and the trial's figures file' (911bd6b61f's parent) is held to the conversion's comment-lines-alone scope - procedure-close takes RULED=<trigger> where an arbiter ruling of accept on that trigger names the task, its out-of-scope files waived as the ruling names them, recorded in the row; and a session commit that names a task in a parenthesis other than '(fix round N)' is not the task's own
      research: rendering
- [ ] T32 [kind: docs/tooling] citation trial 1's lessons written into docs/process/procedures/process-decision-conversion.md before trial 2 (docs/records/measurements/2026-12-15/citation-trials/GATE_PREFLIGHT_FIRST.md, 'Procedure changes' 4-8): (a) a close-out fix round states no other decision's rule or behavior - it points to the owning ident (or names that no ident owns it yet, with the task filed) - trial 1's process-format runs went 7, 7, 13 BROKEN, 9 of run 3's on text the fix rounds wrote, five of them the gate-write guard's behavior; (b) where the decision has not passed process-format since its conversion, process-format runs once BEFORE the citation step, so the close-out judges the citations, not the old conversion's text; (c) the figures file and any change to this procedure are the session's to file, never the trial's hand-in (procedure-close's scope refuses both in a conversion's diff)
      research: rendering
- [ ] T33 [kind: local/tooling] [procedure: process-decision-conversion] citation trial 2 of 5 (the GM's gate, 2026-12-13): `NO_POLLING` run through the conversion procedure's site-list and citation step with trial 1's lessons (T32 filed) - its rules' sites listed and cited, duplicates noted; MEASURED: wall-clock minutes, tokens, sites found, sites missed, duplicates, and each procedure change the run shows is needed (filed for the session to write, per T32 filed (c)); the results go to the GM with trials 1-5
      research: rendering
