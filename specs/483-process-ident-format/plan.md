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

### T43 (a pointer into a split request.md resolves through its parts; staging's make quick red on 477's oversized request.md)

- **Approach**: the pointer reader both coverage readers share, `l7r_gate_core::quoted::words` (`rust/gate/crates/core/src/quoted.rs`; `check process-coverage`'s `notes.rs` and `make coverage-checked`'s `reviews/coverage/words.rs` both call it), reads a split `request.md` whole before it looks for the heading: the index to its end mark, each part the index lists (`` - `request/<nn>-<slug>.md` ``, read beside the request by the same `read`) in order, then what was appended after the end mark - the order `l7r_shared::speckit::archive::request::full_with` gives the plan lint's GM-quote rules. Then 477's request.md is split by `make request-split F=477` (4,851-byte index, one 16,828-byte part). Measured 2026-12-12: the old code failed the new case `quoted::tests::a_pointer_into_a_split_request_reads_its_parts` (1 failed of 4, "specs/477-x/request.md has no heading \"B (2026-12-12)\""); the new code passes it, and `check process-coverage` over the split tree reads all 188 items with no problem (RN-186 and RN-188 resolve into `request/01-2026-12-08-a-task-s-box-ticks-when-it.md`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the reader follows the parts | the new core test, red on the old code | `quoted.rs`'s `unsplit` | none (gate tooling) | the pointer lines rewritten to name the part's path |
| 477's request.md split | `check process-coverage` clean over the split tree | the index and one part, written by `make request-split` | none | - |

### T43 Approach (checklist part A)

1. **The goal, in the world.** A request.md past the md-size bar is split and every reviewer-notes pointer naming its headings still finds the GM's words, so `make quick` is green on staging again.
2. **The constraints.** 484 T53's pointer form (path, heading, opening) unchanged; 477 T294's split (whole dated sections, the index listing every part, a part never edited); a part is the GM's writing, so the notes' pointers are not rewritten to chase it.
3. **Where each comes from.** G: the brief's note (the reader follows a heading into the request/ parts as the GM-quote lint reads them); O: 483 T40's observation (make request-split then make quick, pool tree b3, 2026-12-12) and this task's red run.
4. **Do they describe the world here?** Yes: 477's request.md is 20,323 bytes on this tree's base, measured 2026-12-12 (`wc -c` in pool tree b1). After the split `check process-coverage` reports 188 items and no problem, measured 2026-12-12 (`l7r-gate check process-coverage` in pool tree b1).
5. **The order.** The reader first (red-first), then the split, in one commit so no tree holds the split without the reader.
6. **The exits.** Green: the new core test and `check process-coverage` clean over the split 477 request. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the part list is read from the index's own lines, so the reader needs no directory listing and works on any `read` (the working tree, a test's map).
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/core"` green; `check process-coverage` and md-size clean over the tree.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The check it breaks: `make quick` red on md-size today, and red on process-coverage (RN-186, RN-188) once the printed fix is run.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

### T44 (the GM 2026-12-12, 483 request.md: "Let's give that a try" - the test-derived scenario check, in place of a quiz on every decision)

- **Approach**: `make process-format-bundle` gains a section "The tests of the code citing it" (`rust/gate/crates/checks/src/checks/process_idents/tested.rs`), and `docs/process/process-format.md` and `.claude/agents/process-format.md` a judged rule `tested_behaviors_stated`. The tests are found from `refs.json`'s code files through `decision_quiz`'s `citing` (its citations, and its rules' files under `rust/` or `scripts/`): a `.rs` file's own `#[test]`s, its module's `tests.rs` and `tests/` directory, its parent's `tests/<stem>.rs`, and a guard file's suite `tests/hooks/test-<guard>.sh`. Each Rust test is listed by its name, doc comment, body comments and the string literals it asserts on (16 at most, 4 to 100 characters, a fixture's marks dropped: a line break, `{`, a leading `-`, a path with no word); each suite by its header, sections and `check "<label>" <outcome>` cases. An ident citing no code, or code with no test found, is told to read history.md's Taken bullets instead. Measured 2026-12-12 (the section dumped by a throwaway test over the live tree): the pilot's section is 38,196 bytes (46 tests and suite blocks), 483 T40's decision 28,942 bytes (59 tests: `rust/gate/crates/plan/src/plan/tests.rs`, `plan/tests/*.rs` (10 files) and `plan/history/index/tests.rs`, found from `plan.rs` and `plan/history/index.rs`).
- **The pin** (`process_idents/tests/tested.rs`, `the_pilot_s_bundle_lists_the_four_behaviors_its_quiz_left_cannot_tell`, over the live tree): the pilot's bundle lists the four last gaps of its quiz run 2026-12-12T14-37-41Z (`grades.md` Q17, Q19, Q24, Q28). Red first on the old code: 1 of 1 failed, at its first assertion (no section). Two of the four were asserted by no test, so no tests-derived list could hold them: the rewrap passing (`doc.rs`'s `one_spaced`) and the git directory passing an unbriefed subagent (`unbriefed.rs`'s header). Each gained its test - `a_rewrap_of_a_quotation_over_new_lines_passes` in `rust/guard/src/guards/coordinator_hooks/tests/doc.rs`, and the suite case "its Write of a report under the git directory" in `tests/hooks/test-coordinator-hooks.sh` section 9 (suite 135 passed, 0 failed); both pass on the unchanged guard, so they pin behavior, they change none. The ident's name is joined in the pin, never written whole, so the pilot's `refs.json` `named_by` is unchanged and the pilot is not owed a format review by this task.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the bundle section | the pin and two fixture tests | n/a: tooling | none | n/a |

### T44 Approach (checklist part A)

1. **The goal, in the world.** A `process-format` reviewer sees every behavior the decision's code is tested to do, and names each one the card and why.md leave unstated, so a decision passes without a quiz on each.
2. **The constraints.** process-format.md's judged-rule form; the agent reads its bundle alone; one bundle an ident; 100% line coverage of new code.
3. **Where each comes from.** G: the GM, 2026-12-12 (483 request.md, the test-derived scenario check); O: the pilot's quiz grades of 2026-12-12T14-37-41Z (its last four cannot-tells); R: `docs/process/process-format.md`.
4. **Do they describe the world here?** The four gaps grepped in the pilot's guard tests and suite, measured 2026-12-12 (git grep of replace_all, wrap, diff, .git under coordinator_hooks/ and its suite): replace_all and diff-then-apply each asserted by a test; a rewrap and a subagent's `.git` write asserted by none, so each was given its test.
5. **The order.** After 483 T40 (its decision is the first tried); before the session's process-format run and one decision quiz on it.
6. **The exits.** Green: the pin and the fixture tests pass, `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The pin green over the live tree; the trial itself (process-format on 483 T40's decision, then one decision quiz) is the session's.
10. **Before moving a constant.** n/a: `MOST_CASES` (16) and `CASE_CHARS` (4, 100) are new GUESS knobs.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reviewer of an ident sees its tested behaviors; before, the four the pilot's quiz found unstated passed its format review unseen.

**Found and left?** none - the two untested behaviors (a rewrap, a subagent's report under the git directory) were given their tests, fixed here.

**Performance work?** no

**Decided by a measurement?** no - the trial on 483 T40's decision and its one quiz, which decide whether the cheaper check stands, are the session's to run and record.

