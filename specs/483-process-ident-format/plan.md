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

## Technical Context

Rust: the gate's `checks` crate (`process_idents/`) and `claims` crate (`claims/process/`: `cite.rs`, `found.rs`, `bundles.rs`), tested by `make rust-test CRATE=<crate>`, `make static` and `make done`; Markdown for the agent contracts, the pilot's files and the two notes. Constraints: FR-001 (no other ident's directory changes), the 20,000-byte bar on each new file (spec Assumptions), no file read whole past its need. Single-artifact target, performance goals and bookends: N/A - no generator or engine change.

## Constitution Check

- **I, II**: N/A - no UI in this repository.
- **III, VII, VIII, IX, XII, XIX**: N/A - no pool content, in-world text, generator, map or placement changes.
- **IV. One canonical home**: PASS - the summary has one home, ident.json, which the card and every citation copy and the check holds them to (FR-007); the GM's words stay in request.md or docs/gm-rulings.md, named by feature and task (FR-015; FR-004 until 2026-12-09).
- **V. Protecting the GM's writing**: PASS - no task edits a request.md or text inside SOURCE markers; FR-005 moves nothing out of a request.md.
- **VI. Verify before reporting done**: PASS - each task section's item 9 names its measurement; `make done` for every task.
- **X. Code discipline**: PASS - T01 and T02 ship Rust: `make static` (lint, format, 100% coverage of both crates), red-green tests first; `process_idents/tests.rs` (631 lines) and `settings.rs` (708), measured 2026-12-09 (`wc -l`, the T06 tree), are not grown - new tests go in new files under `process_idents/tests/` and `claims/process/`'s tests beside them.
- **XIII. No known regressions**: PASS - before T01's first edit, `make claims-owed KIND=process` and `l7r-gate.sh check process-idents .` are run on unmodified code; with every ident old, both answer the same after T01 and T02 (D3, D5).
- **XIV. Fix defects where you find them**: PASS - each section's "Found and left?".

## Decisions

Each decision the spec leaves to the plan, with its why. Where the simpler route was taken, the decision says so.

D1, D3, D4, D7, D8 (T01-T04, finished): moved whole to plan-decisions-done.md (arbiter ruling ask:plan-483-size-deadlock; back into a plan/ part when 477 T384 lands)

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d2-to-d10.md`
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

## Review history

- 2026-12-08, round 1: FAITHFUL.

## Task sections

<!-- plan-archive: T01 to T07 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t09.md`
- `plan/02-t10.md`
- `plan/03-t13.md`
- `plan/05-t18.md`
- `plan/06-t19.md`
- `plan/07-t20.md`
- `plan/08-t21-to-t29.md`
- `plan/09-t30-to-t32.md`
- `plan/10-t34-to-t36.md`
- `plan/12-t40-to-t41.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T39 to T39 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->
### T42 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T42 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T43 to T44 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->

### T45 (process-format's first run on PLAN_REVIEWED_BEFORE_TICK, under 483 T40's trial)

- **Approach**: fix round 1 of at most two on `docs/process/PLAN_REVIEWED_BEFORE_TICK/` - each of the run's 26 findings (observed 2026-12-12, method: its verdict file)
  answered in the card, `why.md` or `history.md`, every rule as `plan.rs`, `status.rs`, `sections.rs`, `tick/briefed.rs` and
  `plan-gate.sh` behave (read 2026-12-12), every history reason and figure from the task line or plan section it names;
  `refs.json` regenerated last. The card is 1,562 bytes, was 1,964 (measured 2026-12-12 (`wc -c`)).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the ident's files | n/a: docs | n/a | none | n/a |

### T45 Approach (checklist part A)

1. **The goal, in the world.** No map changes. A reader of the ident answers, from its card and `why.md`, what each rule refuses, where it stops and why, which escape opens it and what to do instead, and finds each change of behavior weighed in `history.md` from its source.
2. **The constraints.** `docs/process/process-format.md`'s rules (483 T14, T29, T44); 483 T40's trial; the brief's card size of about 1.5 KB (observed 2026-12-12, method: the brief's Notes line); `why_no_ids` keeps feature and task ids out of `why.md`.
3. **Where each comes from.** O: the run's verdict (the session's scratchpad `prbt-pf-verdict-1.md`) and its bundle; O: the code read (`plan.rs` `tier_review_owed_for`, `sections.rs` `typo_only`, `status.rs`'s removed-block exemption, `tick/briefed.rs`, `plan-gate.sh`, `land/cheap.rs`, `land/hand_in.rs`); O: the task lines of 461 T06, T08, T75, 464 T09, T138, 451 T141, 477 T384 and 461 plan D4; O: 451 T84's plan section, item 4; O: 477 T309's commit f61cc77a1b.
4. **Do they describe the world here?** Read in this tree on 2026-12-12, at 7e69a40907.
5. **The order.** After 483 T40 (the conversion it fixes); before the third run, 483 T40's stopping rule's.
6. **The exits.** Green: `check process-idents` clean on the delta, `make builder-checks CRATE=rust/gate/crates/plan`, `make quick`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make process-refs IDENT=PLAN_REVIEWED_BEFORE_TICK` then `check process-idents`: no problem in the delta's files (2026-12-12); `make builder-checks CRATE=rust/gate/crates/plan` rc 0 (2026-12-12).
10. **Before moving a constant.** n/a: no constant moves; the Reopens share of the older-features entry is new, 10% of the last 50 landed tasks, a GUESS.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of the ident sees each tested behavior stated and the history's figures as their sources give them; one test's doc comment (`plan/tests.rs`, the 451 T84 red-first) said 6 of the 14 owed landings were held on others' blocks where 451 T84's plan section gives 8 (4 owing nothing of their own beyond the 2 owing nothing, and 4 owing only a filled template's old heading), corrected.

### T45 Decisions

- Finding 1: the card's file paths cut and `TEXTS_CAP` left to `why.md`'s `blocks_judged`; `blocks_judged` on the card is one line, its cases in `why.md`.
- Finding 7: the share 10% of the last 50 landed tasks, a GUESS, matching the first entry's Reopens; a feature older than 243 written as one numbered below 243, the feature that made the gate.
- Finding 10: 477 T309's line said a tierless brief reads as develop-to-main; its commit reads one by its time against 477 T308's brief, from the arbiter's ruling (the trial's start the first brief at builder; a builder-briefed task still owes its review). The history entry says both and why; a task no brief names reads the tier in force, the same commit.
- Finding 11: the figures taken verbatim from 451 T84's plan section item 4; the test's doc comment, which disagreed with it, corrected to 8 of those 14.
- Finding 12: `plan-gate.sh` honors `PLAN_REVIEW_OK` over every row the push owes, the tier-review rows among them (read 2026-12-12); stated on the card and in `escape_when_held`, each row's own step in `builder_tier`.
- Finding 15: the push gated is `main`'s (`sync-with-main.sh`) and each first pass (`land/cheap.rs`'s `GATES`); the boundary's reason given is the spec review gate's, which stands at the same points.
- Finding 16: a measurement is not under `build_half_later`: since 461 T75 its hand-in owes its section as a fix's (`hand_in.rs`, `tick/refusal.rs`); a history entry for 461 T75 weighs it, and `why.md` says why.
- Finding 17: the typo measure stated from `sections.rs` `typo_only`; 375 D6 gives the guarded words' reason but not the limit of three words, so `why.md` says that limit is unexplained.
- Findings 23 and 24: the Approach block refusal is `TASK_APPROACH_ANSWERED`'s (`approach.rs` cites it) and `make decide`'s lint cites no ident; both named under `other_holds`, not stated as this decision's rules. The lint's home folded under 483 T42's box as a note.
- Finding 3: the reason given is the author's own labels letting a narrowing through, written without feature 239's id, which `why_no_ids` keeps to `history.md`.
- Unverifiable sources the run named (243 D1-D5, FR-008, research R1 and R3, 375 amendment 11, 385 D137, 239's request.md) left as written: no finding on them.

**Found and left?**
- Fixed here: the test doc comment of `a_tick_answers_for_its_own_section_the_ticked_ones_and_the_shared_blocks` (`rust/gate/crates/plan/src/plan/tests.rs`) misstated 451 T84's replay figure; observed 2026-12-12, method: its figures set beside 451 T84's plan section item 4.
- Not fixed here: `make decide`'s lint cites no process ident, so no ident states its refusals; its home is the roll-out's, beside the deferral form's. Filed as T42, a note under its box; lands before T19.

**Performance work?** No.

**Decided by a measurement?** No.
