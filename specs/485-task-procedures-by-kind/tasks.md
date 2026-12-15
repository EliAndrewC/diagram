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
- [ ] T40 [kind: local/tooling] make procedure-close (rust/gate/crates/plan/src/plan/procedure/close.rs) checks the format verdict, quiz and claims triage but not that the ident's new citations were judged: T28's close-out step (make claims-bundle KIND=process IDENT=<IDENT>, process-drift, make claims-checked KIND=process) can be skipped and the row still written - refuse the close while a claim citing the ident owes process-drift (18 for GATE_PREFLIGHT_FIRST after 485 T24), the plan crate reading the claims crate's owed list or a DRIFT=<claims-checked reply> argument
      research: rendering
- [ ] T41 [kind: docs/tooling] NO_POLLING's root CLAUDE.md citation (line 87, PROCESS: NO_POLLING.busy_waits, 136 bytes on every session launch) moves to its full-text page docs/process/efficiency-tooling/part-4.md line 46 ('never poll'), by 485 T38's ruling of the conversion procedure's citation step; make process-refs rewrites docs/process/NO_POLLING/refs.json
      research: rendering
- [ ] T42 [kind: docs/tooling] COORDINATOR_KEPT_AWAKE's directory is behind its code (found by 485 T39): CLAUDE.md and why.md say wait_for_conditions' and watchdog_idle_wake's code is still to come, but make wait-for (rust/guard/shared/src/wait_for.rs, 477 T397) and make watchdog (rust/gate/crates/lane/src/watchdog.rs, 477 T398) run; the watchdog is started at SessionStart and each Stop (pool_idle_hooks/autostart.rs, 477 T488, T515), passes the Held and Stalled holds and steps the lane-wait itself as the session's one wake-up (477 T494, T548), and the Stop's blocks name make watchdog, not lane_wait_running's make lane-wait - no history.md entry weighs T488, T494, T515 or T548; and no process-format run has passed on it since its conversion (485 T32 (b)): rewrite the card, why.md and history.md from those tasks' lines, then process-format
      research: rendering
- [ ] T43 [kind: local/tooling] A behavior no COORDINATOR_KEPT_AWAKE card rule names (found by 485 T39): rust/guard/src/guards/pool_idle_hooks/again.rs refuses a second make lane-wait of the clone while one runs (468 T216) and a lane-wait while the clone's watchdog runs (477 T548), its escape LANE_WAIT_OK in the command; 485 T39 cited it ident-level alone - name its rule on docs/process/COORDINATOR_KEPT_AWAKE/CLAUDE.md with a history.md entry (with T42's rewrite), or rule it another ident's, and cite the site by that rule
      research: rendering
- [ ] T49 [kind: mechanism/tooling] a new-layout ident's history.md has no parts: docs/process/COORDINATOR_ONLY_ORCHESTRATES/history.md stands at 20,000 bytes, the md-size bar exactly, after 485 T48's format pass (it reached 23,416 with the entries the format rules owed, trimmed to the bar), so its next entry (485 T47's citation trial, any rule change history_on_change owes) is refused by md-size, and check process-idents, the process-format bundle, the decision-quiz bundles and history_bullets/runs_under_entries read history.md alone - give history.md parts (history/<nn>-<topic>.md, by date) read by every reader, or a per-ident exemption the format doc rules on
      research: rendering
- [ ] T53 [kind: local/tooling] a command that expands process rule citations (the GM, 2026-12-15: "We should be able to run a command line tool which takes a list of process rules like NO_POLLING.busy_waits and COORDINATOR_ONLY_ORCHESTRATES.main_session_alone and then prints: the title of the process decision; the rule summary bullet point from the process decision's CLAUDE.md; the explanation bullet point from the process decision's why.md - Thus avoiding this repetition while still allowing us to pull exactly the information we need without loading the entire file."): make process-rule RULES="<IDENT>.<rule> ..." prints, per rule, the decision's title, its card bullet and its why.md bullet; a bare IDENT prints the card's summary line; an unknown ident or rule is refused naming the decision's rules
      research: rendering
- [ ] T54 [kind: local/tooling] citations drop the copied summary (the GM, 2026-12-15, on '<!-- PROCESS: NO_POLLING.busy_waits - A wait the harness tracks is not polled: ... -->': "Do we really need the whole thing? As opposed to just <!-- PROCESS: NO_POLLING.busy_waits -->?" ... "Why do we need it in code though?" ... "it's the wrong level of detail"): a citation is the bare PROCESS: <IDENT>[.<rule>], everywhere; process_idents/summary.rs stops requiring the summary on a citation (483 T02, FR-006/FR-007, plan D5 amended - the summary stays as the card's first line), make process-cite rewrites every existing citation to the bare form in one sweep, and the conversion procedure's citation form (485 T24's change) says so; waits on T53 filed so a builder reading a bare citation has the command to expand it
      research: rendering
- [ ] GM review (make gm-reviewed F=485) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
- [ ] T50 [kind: docs/tooling] duplicate for WHO_MAY_WRITE_WHERE's conversion: its decision.md line 15 (THE THIN COORDINATOR, HELD BY A GUARD, 461 T129) records the whole of COORDINATOR_ONLY_ORCHESTRATES's coordinator_hooks rules a second time (folded there by 481 T10), and rust/guard/src/guards/coordinator_hooks.rs lines 1-2 cite both idents; found by 485 T47's citation run - WHO_MAY_WRITE_WHERE is unconverted, so the dedup is its conversion's
      research: rendering
- [ ] T51 [kind: local/tooling] procedure-close's scope (rust/gate/crates/plan/src/plan/procedure/close/scope.rs) refuses docs/settings/process-citation-baseline.jsonl, which check process-idents makes a citation run prune: 485 T47 citing PERMIT_SECONDS (coordinator_hooks.rs) and ONE_LINE_COMMANDS (coordinator_hooks/logs.rs) left 2 baseline lines that check refuses until 'check process-idents --prune' drops them, a change outside the opening check's files= - admit the prune's deletions of lines naming a file that cites the ident
      research: rendering
- [ ] T52 [kind: docs/tooling] no process decision records make file-staged's hold-back of a feature directory the landing's first pass would refuse (468 T13, rust/gate/crates/land/src/land/file_staged/held.rs); COORDINATOR_ONLY_ORCHESTRATES's why.md (filings_own_files) points to it as unrecorded, found by 485 T47's fix round 1 - name its owning ident
      research: rendering
