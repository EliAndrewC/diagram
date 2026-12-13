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

## Review history

- 2026-12-08, round 1: FAITHFUL.

## Task sections

<!-- plan-archive: T01 to T07 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t09.md`
- `plan/02-t10.md`
- `plan/03-t13.md`
- `plan/06-t19.md`
- `plan/08-t21-to-t29.md`
- `plan/09-t30-to-t32.md`
- `plan/10-t34-to-t36.md`
- `plan/15-t53.md`
- `plan/17-t56.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T57 to T57 moved to plan-done.md, 2026-12-13 (feature 375 FR-044) -->
### T58 (T57's finding: the writer's blindness was held by its instructions alone)

- **Approach**: a new module `rust/gate/crates/checks/src/checks/decision_quiz/blind.rs`, asked by `make decision-quiz` before
  any writer draft is taken in - the first set (`decision_quiz.rs`'s `step`) and more scenarios beside a stored set (`intake.rs`'s
  `more`) - and ahead of the form checks, so a draft that is not blind is never mended in place. It reads the writer's transcript
  and refuses the draft, naming each line it found and the fix (a fresh `decision-quiz-writer` on the bundle, which writes the
  draft again), where the transcript shows:
  - a tool input (any string under a `tool_use` item's `input`) naming `docs/process/<IDENT>` with the name whole - followed by
    `/`, the end or any character no ident holds, so `ls -R docs/process/<IDENT>` counts and `docs/process/<IDENT>_TWO/` does
    not;
  - a `nested_memory` attachment whose path lies under `docs/process/<IDENT>/`.

  Which transcript: the agent `WRITER=<agent id>` names (new on `make decision-quiz`, `--writer` on the gate command), found as
  `make review-cost` finds one (`l7r_shared::ledger::cost::transcript`); else the newest `agent-*.jsonl` (by mtime) whose
  `.meta.json` says `agentType` `decision-quiz-writer` and whose text names this ident's writer bundle directory. Where neither
  finds one, the draft is refused with the `WRITER=` fix. Red-first (2026-12-13): `tests/blind.rs`'s case on the old code, 0 passed,
  1 failed - the set whose writer ran `cat docs/process/SOME_RULE/CLAUDE.md` was taken in.
  - Decisions the task line left open: (a) the path without its trailing `/` counts (the history writer's own call opened `ls -R
    docs/process/COORDINATOR_ONLY_ORCHESTRATES;`), the name kept whole so a longer ident is not taken for it; (b) an attachment of
    any file under the directory counts, not its CLAUDE.md alone (`measurements/CLAUDE.md` is the decision's file too); (c) the
    newest writer must name this ident's bundle, so another ident's writer is never judged for it; (d) no transcript found is a
    refusal, not a pass, since a set nothing vouches for is unchecked (the two writers T57 read were `general-purpose`, before T18
    typed them: such a run names its agent by `WRITER=`).
  - The tests' `at()` lays a blind writer's transcript once, so every earlier case of the quiz runs through the check as it stood.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the intake's transcript check | the two writers' breaches refused, pinned by `tests/blind.rs` | n/a, no engine output | none | n/a |

### T58 Approach (checklist part A)

1. **The goal, in the world.** A decision quiz's stored questions were written by a writer that never saw the card they test, and the tool, not the writer's obedience, holds it.
2. **The constraints.** FR-028, FR-030; plan D14, D15; T41 (no read inside `docs/process/<IDENT>/`), T57's finding.
3. **Where each comes from.** G: the GM 2026-12-11, the quiz as a test of whether a future session learns what it needs; O: the
   two writers' transcripts T57 read (af5088cbd3df99932's `cat`, a8ae85fac1fd40288's `nested_memory` at 2026-12-12T14:06:00Z),
   their shapes read again 2026-12-13 (`tool_use` items under `message.content`, `attachment.type` `nested_memory` with its
   `path`, the `.meta.json`'s `agentType`).
4. **Do they describe the world here?** Yes: the test transcripts are written in the shapes those two files hold (observed 2026-12-13, method: `grep` of both `agent-<id>.jsonl` files and `cat` of their `.meta.json`).
5. **The order.** After T41 and T57; before the pilot's next writer (T36's run) is taken in.
6. **The exits.** Green: the blind cases red on the old code and green now, the crate's tests whole. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE=rust/gate/crates/checks` green, `tests/blind.rs`'s two cases among it (measured 2026-12-13 (`make builder-checks`, its log: checks 498 passed, gate 17, land 770, lane 1100)).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The check it adds: a set written with the card in view (T57's two) is refused, so the quiz's PASS stands on a blind key.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

### T59 repair r488 (check-2512 red in hooks-changed; process-format run 1's verdict)

- **Approach**: r488 hands the conversion of `GATE_PREFLIGHT_FIRST` in again, 7237f27e26's text with the 22 BROKEN findings of
  process-format run 1 (2026-12-13) fixed, by class: `decisions_weighed` (2: an undecided Taken bullet and a later event cut
  from history.md), `behavior_named` (1: `PREFLIGHT_OK` folded into `cheap_first`), `no_duplication` (5: the run's figures and a
  rejected option's reason cut from why.md, a Taken bullet pointed to why.md), `task_share_thresholds` (3: the coverage
  Reopens and the conversion's Reopens and trigger as shares of the last 50 landed tasks, a bound from above, GUESS),
  `history_on_change` (4: one entry for each change to the tree check and the probe refusal - 449 T222, 449 T247, 451 T229,
  451 T446, 461 T28, 462 T595, 484 T04, 477 T330 and feature 385's fix), `reasons_sourced` (2: 449 T070's plan item named,
  `noted.jsonl`'s commit named with its reason said unsourced), `rules_testable` (4: no escape and what to do on
  `tree_still`, `derived_in_quick` and `quick_engine_last`; `PREFLIGHT_OK`'s case said unstated, none supplied),
  `scope_and_reason` (1: another feature's records said unexplained) and `tested_behaviors_stated` (2: the lane tree's own
  writes alone; `--skip-quick` a test seam); `refs.json` regenerated without the stray log. Check-2512's red in
  make-only-hooks (two builder-done cases, "the layout resolver gave no answer ... (asked unbuilt)") did not reproduce:
  `make hooks-test SUITE=make-only-hooks` green in b4 with the same Makefile comment line (2026-12-13), so nothing changed for it.
- **Review**: the procedure `process-decision-conversion` stands in for the plan review; its close-out reviews this change -
  process-format run 2, the decision quiz and `make procedure-close`.

### T60 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T60 Approach (checklist part A)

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

