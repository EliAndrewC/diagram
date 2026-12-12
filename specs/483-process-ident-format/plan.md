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
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D12 - the third revision (US7 scenarios 1 to 3, FR-024 and FR-025; T15).** Reopens: escapes above 10% of the last 50 landed
tasks (`make guard-log GUARD=coordinator`'s escapes over main's tick subjects in the same span), or over a quarter of the agent's
last 20 amendments taking more than five rounds (the specs' Review history lines), each figure a GUESS, the plan's. The card: a
`**Who and where:**` list after the rule holding `main_session_alone` and `pool_required`, `git_writes` in Enforced by, the
Escape a list holding `edit_permit` and `escapes_separate`; on the card since `rules.rs` reads rules only from its list lines,
so it grows past about 1.5 KB (1,983 bytes, observed 2026-12-11, method: `wc -c`), the plan's choice, said in pilot.md. why.md: each behavior
paragraph opens with its rule bare, the program writes as `git_writes`' limit. Code (HELD, `make guard-edit`): each exit in
`coordinator_hooks.rs` and its modules names `COORDINATOR_ONLY_ORCHESTRATES.<rule>`; `make process-refs` reruns. pilot.md: each
2026-12-11 note with its change, and each choice as US7 names it.

**D13 - the format review (US7 scenarios 4 and 5, FR-026 and FR-027; T14, after T15).** `docs/process/process-format.md` (the
plan's path): a list line a rule, `` - `<name>` (checked|judged): ``, its text and its scenario, US7 scenario 5's list. Checked,
red-green in a new `process_idents/format.rs`: each checked rule not already held (`rules.rs`, `refs.rs`, `summary.rs`,
`ident.rs` keep theirs), scenario 4's `[A-Z][A-Z0-9_]*_OK` outside backticks and an ident name ending `_OK` among them, a
new-layout ident only. Judged: `.claude/agents/process-format.md`, its tier in `agent_models.rs` (Opus at medium, as
`record-format`; a GUESS), given one ident's directory and the standards file, never its author's context. Owed as
`record-format` is: `make process-format-owed` lists each new-layout ident a delta adds or changes; each pass's findings are rows
of `docs/records/review-ledger/`, one a finding (or "caught nothing"), written by the session as for every reviewer, and its
verdict is kept nowhere under `results/` (a verdict is a conclusion, US5 scenario 11) nor in history.md (a review done, which
US7 scenario 5's judged rule keeps out); pilot.md gives the pilot's (scenario 7). The plan's choice.
The roll-out's wave: a check-wave over every rewritten ident. First run: the pilot after T15.

**D14 - the history quiz (US7 scenario 6, FR-028; T16, after T15).** A writer agent given the source and no history.md writes
`measurements/quiz/questions.md`: ten questions (a GUESS), each with its answer and source, read in the order task lines,
request.md, arbiter rulings, then transcripts only for the pilot or where they are an answer's only record. `make history-quiz
IDENT=` writes the readers' bundles (the directory; it less history.md; on the pilot alone, the full source, the key held back)
and the grader's under `measurements/quiz/<UTC>Z/`, outside `results/` and listed by no history.md entry (US7 scenario 6, its
exception); the session dispatches the readers, then the grader, and the run keeps the grader's
counts and each dispatch's token counts. The pilot's run comes before the GM decides. At the roll-out, five idents (a GUESS,
the session's answer to his cost question of 2026-12-11) are quizzed, chosen by criteria when the roll-out starts: the oldest
or longest history, the most escaped, one reopened, a small simple one and one re-proposed in a transcript. A rerun is made
only when an ident's history.md changes, and reuses its stored questions.

**D15 - the decision quiz (US8 scenarios 1 to 4, FR-030 and FR-031; T30, T28 folded in; amends D14).** Renamed whole, the plan's
choice of reach: `make history-quiz` becomes `make decision-quiz`, the gate's `check history-quiz` and its module
`checks/history_quiz.rs` and `history_quiz/` become `decision-quiz`, `decision_quiz.rs` and `decision_quiz/`, the bundles' `l7r-history-quiz/` becomes `l7r-decision-quiz/`;
no alias is kept (US8 scenario 1: the old name goes). The question-writer's bundle tells it to write about half scenario questions
(a GUESS, the session's): a situation, then what the guard does, which escape applies and what to do instead, keyed to the
rule's exit in the code (a citing file refs.json lists, with the exit's line as found there) and its task line; it is given those code files
and no file of the ident's directory but refs.json, which is generated (the plan's choice). History questions stay as D14 has
them. `READERS="reader [no-history] [full-source]"` names a run's readers: unset, an ident's first run has D14's three; a rerun
names only `reader`, and the grader grades the readers it has; `AGENTS=` records the named roles alone. A run is owed when
any file of the decision (CLAUDE.md, why.md, history.md, ident.json, `measurements/CLAUDE.md`) or a
`measurements/quiz/questions*.md` has changed since the last run (the plan's test: those files' blob ids, kept in `run.json`;
refs.json, generated, a measurement script such as the pilot's `measurements/git-writes.py`, and the run directories are not
the decision's files, the plan's reading of US8 scenario 3; the pilot's directory listed whole, 2026-12-12), replacing
D14's history.md alone. The summary states the bar: PASS at no answer confidently wrong, else the questions that are.
The pilot: scenario questions written into `measurements/quiz/questions-3.md` (the plan's name, as `questions-2.md` stands)
until about half the set (14 history questions stand, observed 2026-12-12, method: the `## Q` headings of `questions.md` and
`questions-2.md`); then, for each confidently wrong answer, the pilot's files edited from the key's named source (never from the
key's wording), `make process-refs` and `check process-idents` run, and a rerun with `READERS=reader`, until a run passes. Each
run stays under `measurements/quiz/<UTC>Z/` as D14 keeps it.

**D16 - the capture rules and the pilot's two gaps (US8 scenario 5, FR-031 and FR-032; T29; amends D13).** Four judged rules
added to `docs/process/process-format.md` in D13's form, each with its scenario; the names are the plan's:
`history_on_change` (every change to a rule's behavior adds a history.md entry; 483 T19 checks a cited exit with the roll-out, the check below a task line), `reasons_sourced`
(each entry's reasons taken from its named source, the feature and task or ruling it names; `--format-bundle` adds to each
ident's bundle the text each entry names - the task's line from that feature's tasks.md or tasks-done.md, the request.md
section or ruling - and the agent judges each reason against it), `rules_testable` (the plan's reading of "every rule has a scenario the quiz can test": each named rule gives, on the card
or in why.md, what happens when it fires, its escape and what to do instead, enough to answer a scenario question) and
`scope_and_reason` (each named rule states what it covers and why, on the card or in why.md). The check is `process_idents`'
(the plan's place): a ticked line of a `specs/*/tasks.md` or `tasks-done.md`, ticked after the check lands, that declares a
change to `<IDENT>.<rule>` of a new-layout ident is refused unless that ident's history.md names its `<feature> T<n>`. The
marker that declares the change is the plan's choice: `changes <IDENT>.<rule>` on the task line, which `history_on_change`
has a task that changes a rule's behavior carry; a line citing a rule without it is not read (scenario 5, FR-013).
`.claude/agents/process-format.md` names the four among the rules it reads. The pilot: Q7's reason (the first amendment agent
only drafted because a subagent cannot dispatch) goes into the history.md entry on that agent as a reason of its Weighed or
Rejected bullet, taken from the source Q7's key names; Q10's (`scratchpad_reads` covers any Claude scratchpad, since a handover
is often an earlier session's) goes on the card's `scratchpad_reads` line and why.md's paragraph on it, likewise; `make
process-refs` reruns and `check process-idents` passes.

**D17 - process-format's new ground and stopping rule (US8 scenario 6, FR-033; T31).** The pilot's four bundles,
in order, are `/diagram/.git/l7r-process-format/` `20261212T052330Z`, `20261212T053751Z`, `20261212T055225Z` and
`20261212T060047Z`; `20261211T121357Z` is not the pilot's (the session's word, 2026-12-12). Their verdicts (13, 16, 5 and 10
findings, 44 in all, observed 2026-12-12, method: one finding per BROKEN entry of each verdict file, an entry being each BROKEN
line and each numbered item under one - run 2's one `no_duplication` line holds items 1 to 10, its eleventh marked "counted
with 4" and counted as part of item 4; run 1's header says 12, its entries are 13)
were never ledger rows; they stand in
`/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/process-format-verdict-1.md` to `-4.md`. T31's
builder first copies each verdict into `docs/records/measurements/2026-12-12/483-t31/` (`verdict-1.md` to `verdict-4.md`),
beside `findings.tsv` and `summary.md`, and reads each finding there. Each finding is classed by a fixed-string search of its quoted words in each earlier bundle: found in the same file of an earlier bundle, old
text an earlier run saw; that file in an earlier bundle but the words not, text a fix introduced; the file in no earlier bundle,
a file new to the bundle; the words overlapping an earlier finding that a fix answered, a finer reading of a fixed finding,
which is judged by hand. Where two classes fit, the first in that order is taken (the plan's choice); every finding's row
carries its quoted words, as all 44 quote some (observed 2026-12-12, method: each entry of the four verdict files read whole). The rows (run, finding, file, class, words) and a count of each class a run are saved
as `docs/records/measurements/2026-12-12/483-t31/findings.tsv` and `summary.md`; these two and the four verdict files are
each named by the entry the task's "Decided by a measurement?" writes. The stopping rule is written from those counts as a section of process-format.md and a line of the agent's
contract, each of its numbers a GUESS against them; T31's example (at most two fix rounds an ident, a third run's findings on
text earlier runs saw going to the round arbiter, `make arbiter-ask`) is weighed first.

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
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T30 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T30 Approach (checklist part A)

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

### T31 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T31 Approach (checklist part A)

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

### T32 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T32 Approach (checklist part A)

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

### T33 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T33 Approach (checklist part A)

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

