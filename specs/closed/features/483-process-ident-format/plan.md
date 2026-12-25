# Implementation Plan: the process ident directory's format - one pilot ident for the GM's review, and the summary on each citation

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-08 | **Spec**: `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, for the spec lint, judged FAITHFUL with it in the plan's round 1, 25a4d67abd)

**Input**: `spec.md`; `request.md`, whose sections the spec points to ("The overnight pilot (2026-12-08)" and "The overnight plan, as the session answered the GM's request (2026-12-08)" set this plan's reach). This plan quotes none of the GM's words; it names the spec's ids.

## Summary

Only what is done before the GM's morning review (spec FR-011): the tooling that does not depend on the new layout's final shape, then the pilot built on it, then 482's proposal written. T01 makes check-process-idents, the process-claims fingerprint, both bundles and the two agent contracts read both layouts (US3, FR-009). T02 adds the `summary` field, its citation check and the rewrite target (US2, FR-006 to FR-008). T03 restyles `COORDINATOR_ONLY_ORCHESTRATES` (US1, FR-001 to FR-005) and runs T02's target on its citation, so it lands passing both. T04 writes 482's proposal (US4, FR-010). The other 103 idents (observed 2026-12-07, method: the request's count at 22c14a227c, less the pilot), their summaries and the rewrite of `docs/process/process-idents.md` wait for the GM's review (spec Scope) and are no task here.

Amended 2026-12-09 (spec US5, FR-012 to FR-019, after the GM's review of the pilot): T06 holds the check to the revised new layout, adds
the generated references file and its target, and writes the pilot's measured self-assessment (D2 and D5 as amended, D10, D9's
ident.json part); T07, after it, revises the rest of the pilot and pilot.md (D9), and the pilot goes back to the GM for another
review, revised again on each until he says to move forward. The other 104 idents still wait (FR-001; observed 2026-12-09, method: the session's count of 105 in request.md, less the pilot).

Amended 2026-12-10 (spec US6): T11 revises the pilot again (D11).

Amended 2026-12-11 (spec US7): T15 revises the pilot (D12); after it T14, the format review (D13), and T16, the history quiz
(D14), each run on the pilot and added to pilot.md; the pilot then goes back to the GM (FR-029).

Amended 2026-12-12 (spec US8): T29 writes the capture rules and closes the pilot's Q7 and Q10 gaps (D16); T30 makes the history
quiz the decision quiz and reruns the pilot's until none is confidently wrong (D15), its last rerun after T29's edits; T31
measures process-format's new ground and writes its stopping rule (D17), at any time before T33. T33, after all three, converts one
more ident to their rules without a quiz and quizzes it blind (spec US8 scenario 9, FR-035; D18). The pilot then goes back to the
GM with the trial's verdict (FR-034).

Amended 2026-12-15 (spec US9, FR-036 and FR-037): no task of 483's; 485 T54 builds D5's and D6's amendments (bare citations)
and 485 T53 builds D19 (the rule command).

## Technical Context

Rust: the gate's `checks` crate (`process_idents/`) and `claims` crate (`claims/process/`: `cite.rs`, `found.rs`, `bundles.rs`), tested by `make rust-test CRATE=<crate>`, `make static` and `make done`; Markdown for the agent contracts, the pilot's files and the two notes. Constraints: FR-001 (no other ident's directory changes), the 20,000-byte bar on each new file (spec Assumptions), no file read whole past its need. Single-artifact target, performance goals and bookends: N/A - no generator or engine change.

## Constitution Check

- **I, II**: N/A - no UI in this repository.
- **III, VII, VIII, IX, XII, XIX**: N/A - no pool content, in-world text, generator, map or placement changes.
- **IV. One canonical home**: PASS - the summary has one home, ident.json, which the card copies and the check holds it to (FR-018; citations copied it too until 2026-12-15, FR-036); the GM's words stay in request.md or docs/gm-rulings.md, named by feature and task (FR-015; FR-004 until 2026-12-09).
- **V. Protecting the GM's writing**: PASS - no task edits a request.md or text inside SOURCE markers; FR-005 moves nothing out of a request.md.
- **VI. Verify before reporting done**: PASS - each task section's item 9 names its measurement; `make done` for every task.
- **X. Code discipline**: PASS - T01 and T02 ship Rust: `make static` (lint, format, 100% coverage of both crates), red-green tests first; `process_idents/tests.rs` (631 lines) and `settings.rs` (708), measured 2026-12-09 (`wc -l`, the T06 tree), are not grown - new tests go in new files under `process_idents/tests/` and `claims/process/`'s tests beside them.
- **XIII. No known regressions**: PASS - before T01's first edit, `make claims-owed KIND=process` and `l7r-gate.sh check process-idents .` are run on unmodified code; with every ident old, both answer the same after T01 and T02 (D3, D5).
- **XIV. Fix defects where you find them**: PASS - each section's "Found and left?".

## Decisions

Each decision the spec leaves to the plan, with its why. Where the simpler route was taken, the decision says so.

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d10.md`
- `plan/decisions-02-d11.md`
- `plan/decisions-03-d12-to-d16.md`
- `plan/decisions-04-d17.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D18 - the validation trial (US8 scenario 9, FR-035; T33).** T33 starts only once T29, T30 and T31 have landed. Its builder first
names the trial ident in T33's plan section with why, by scenario 9's criteria (the session's), before any of its files change;
the plan names no ident now. The ident is converted to the new layout the pilot holds, by `docs/process/process-format.md` with
T29's four capture rules, its bundle and its check, no quiz run while it is written; process-format reviews it until D17's stopping rule ends the rounds. Then
`make decision-quiz` runs on it once as a first run (D15: the reader and the control without history.md, the full-source control being the
pilot's alone, FR-028),
stored in its `measurements/quiz/`, and the grades are judged by scenario 9's two bars. The verdict and its figures go to
pilot.md (FR-034), a fail with the lesson it shows missing; no second trial ident is converted under this plan (scenario 9).

**D19 - the rule command (spec US9 scenario 4, FR-037; built under 485 T53).** `make process-rule RULES="<IDENT>.<rule> ..."`,
the name the session's filing, running `l7r-gate.sh check process-idents --rule <rules> <root>`, a mode beside `--view`, `--owed`
and `--cite` (the plan's choice, the simpler route: the ident reader is already there). The title is CLAUDE.md's first line; the
card bullet is the one opening `` - `<rule>`: ``, with its indented lines; the why.md bullet is the one whose bold label names
`` `<rule>` ``, with its indented lines. US9 scenario 4's refusals exit 2 naming the reason, the unknown rule's naming the
decision's rules (the plan's choice).

## Review history

- 2026-12-08, round 1: FAITHFUL.

## Task sections

<!-- plan-archive: T01 to T07 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
<!-- plan-archive: T19 to T19 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
### T19 Approach (checklist part A)

1. **The goal, in the world.** A guard's or tool's changed refusal reaches its decision's files in the commit that changes it, with nobody remembering to ask.
2. **The constraints.** FR-001 (an old-layout ident is not held to rules); D11's `<IDENT>.<rule>`; D16's `history_on_change`, whose text promised this check; nothing standing is refused, only a delta.
3. **Where each comes from.** G: the GM, 2026-12-12, 477 request.md; the task line; O: the count in item 4.
4. **Do they describe the world here?** 68 of 689 commits added such a line, 53 of those with no history.md in the commit, measured 2026-12-21 (`git show -U0` of each of the 689 non-merge commits of the last 7 days touching rust/gate, rust/guard, the Makefile or scripts, its added lines in files citing a new-layout ident searched for the refusal words).
5. **The order.** The delta's exits, the bare refusal, then the hand-in's question.
6. **The exits.** Green: the tests of `process_checks`, `land_hand_in` and `tree` pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the refusal words are a stated list, its limits written in `exits.rs`'s opening (NOT SEEN).
8. **The budget.** One landing.
9. **Done, measured.** A new refusal citing its decision bare is refused by `--delta`; one with its rule named is handed in only with its decision answered for: both pinned by tests.
10. **Before moving a constant.** n/a: none moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks `history_on_change` (docs/process/process-format.md): a rule's behavior changes with no entry weighing it.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T30 to T30 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->
### T30 Approach (checklist part A)

1. **The goal, in the world.** A quiz that says whether a process decision's files convey its rules well enough not to be misunderstood, rerun at the reader and grader's cost alone once its questions are written.
2. **The constraints.** Spec US8 scenarios 1 to 4, FR-028, FR-030, FR-031; plan D15 (amends D14); T16's cost rule (the GM's 2026-12-11 limits, T28).
3. **Where each comes from.** G: the GM, 2026-12-12 (the decision quiz) and 2026-12-11 (the full-source control on the pilot only). O: the pilot's 14 stored questions, all history (the `## Q` headings of questions.md and questions-2.md, 2026-12-12).
4. **Do they describe the world here?** Yes: one new-layout ident, the pilot, its stored set 14 history and 0 scenario, measured 2026-12-12 (the `## Q` headings and their `kind:` lines); its exits are in `scratch.rs`, `unbriefed.rs` and `logs.rs`, which refs.json lists only under `rules`, so the citing list takes `rules` code files too.
5. **The order.** After T25 (the parts) and T32 (refs.json at landing); before T33's blind trial, which runs this quiz, and T36, the pilot's rerun.
6. **The exits.** Green: `checks::decision_quiz::tests` (rerun, scenario, form, parts, trace) and `make builder-checks CRATE=rust/gate/crates/checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Red-first: with stubs (no `Step.readers`, `owed()` always true) 6 of 24 tests failed (5 new and the flow test changed for a reader-alone rerun); after, 26 of 26 with two edge tests (merge, a more-mode `AGENTS=`); the crate's 480 tests green (`make builder-checks`, 2026-12-12).
10. **Before moving a constant.** n/a; SHARE (2 in 5, `PROCESS: GUESS`) is new, D15's "about half" read as a floor.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A new run took an earlier run's `grader/grades.md` left in the bundle dir as its own grades before any grader was dispatched (the rerun test, red at the rerun's answers step).

**Found and left?**
- A new run read a stale `grader/grades.md` from an earlier run as its own grades, so a rerun could be summarized from the last run's grading: fixed here (`start` removes the grader bundle dir; the rerun test pins it).
- The 2026-12-12T11-40-17Z run, graded by hand outside the tool, had no summary.md and a run.json naming three readers, so the tool held it open owing two readers' answers: fixed here, closed with a hand-written summary.md from its grades-reader.md (12 / 2 / 0, PASS, no tokens recorded); run.json left as written.

Built here: T28 - a run names its readers (`READERS=`), a rerun the reader and grader alone.

**Performance work?** No - a mechanism.

**Decided by a measurement?** No.

<!-- plan-archive: T31 to T32 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->
<!-- plan-archive: T33 to T35 moved to plan-done.md, 2026-12-13 (feature 375 FR-044) -->
### T65 Approach (checklist part A)

1. **The goal, in the world.** The guard log's `escaped` rows of the coordinator guard are held calls passed by a reason, so the
   ident's falsifier measures the rule's bypass and not tokens put on calls that needed none.
2. **The constraints.** `COORDINATOR_ONLY_ORCHESTRATES.escapes_separate` and `edit_permit` (a reason still opens the permit,
   held call or not); no refusal weakened or added.
3. **Where each comes from.** O: 483 T64's replay and T65's task line.
4. **Do they describe the world here?** The code read 2026-12-21: `grant` and `record("escaped", ..)` ran before any rule.
5. **The order.** After 483 T63 and T64, whose passes it records alike.
6. **The exits.** Green: `make builder-checks` over `rust/guard/session` and `rust/gate/crates/measure_session` and `make
   guard-messages SUITE=coordinator-hooks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `a_token_on_a_call_no_rule_held_is_recorded_passed_not_escaped` (held calls `escaped`, unheld ones
   `passed`), the repair cases of `tests/takes.rs`, the guard suite's log rows, and guard_log's `--event` test pass.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The escape count, `COORDINATOR_ONLY_ORCHESTRATES`'s falsifier, overstated the bypass by 80 of 206.

**Found and left?**
- observed 2026-12-21, method: thirteen guards of `rust/guard/run_state` and `rust/guard/tree_rules` that log an escape read by
  eye: gate, measure, shell-check, readme, discard, main-tree, no-branch and ledger record `escaped` before asking whether any rule
  held the call. Not fixed here: those guards stand in other crates, each with its own judgment to put first, and none counted by
  this falsifier. Filed as T68; lands before T19.

**Performance work?** no

**Decided by a measurement?** no - 483 T64's replay, recorded in its section, is the finding; no new figure was taken
<!-- plan-archive: T66 to T67 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
