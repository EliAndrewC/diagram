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

## Review history

- 2026-12-08, round 1: FAITHFUL.

## Task sections

<!-- plan-archive: T01 to T07 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t09.md`
- `plan/02-t10.md`
- `plan/03-t13.md`
- `plan/04-t17.md`
- `plan/05-t18.md`
- `plan/06-t19.md`
- `plan/07-t20.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T21 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T21 Approach (checklist part A)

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

<!-- plan-archive: T22 to T25 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->

### T26 (rustc's slot test 2 of 20 red under load, lane-412: a look at `ahead` read as a waiter - the race is in the code, the test only met it)

- **Approach**: the race is in 477 T358's look at the `ahead` file, not only its test. A look (`slot/ahead.rs`'s `held`, `build-slot.sh`'s `_build_slot_ahead_held`) took an EXCLUSIVE `flock -n` for an instant; a child another thread or process forks while the look's file is open holds a copy of it until its exec, so the lock outlives the look, and the next look read it Busy - "a build waits ahead" - with none waiting. In the test the patient thread's last look at `ahead` was so kept by a concurrent test's fork when the main thread's `spare` looked, red at `slot.rs:605`. In use the same false waiter cost a check's take or a pre-warm one poll. The fix: a look takes a SHARED lock (`slot.rs`'s new `try_lock_as(.., "-s")`, `ahead.rs`'s `look`; `flock -s -n` in the shell), which every other look passes and only a waiter's exclusive lock refuses. The behavior 477 T358 pins is kept: while a waiter holds `ahead` exclusively, no counted wide slot is free or spare, and once it lets go one is (the test above, unchanged, and test-l7r-gate.5 #16 a-d green). With looks shared the old test is deterministic: the patient's own look passing proves no exclusive lock remains, and nothing takes one after. Measured 2026-12-12: the new test `a_look_at_the_ahead_file_is_no_waiter_however_long_its_lock_is_kept` (a look's file kept open, as a fork's copy keeps it) red on the old look, green after; test-l7r-gate.5's new case (e) red on the old shell look ("got [waited]"), green after; `make under-load CMD="make rust-test CRATE=rust/gate/crates/rustc FRESH=1 REASON='483 T26 flake under load'" COPIES=5 LOOPS=10 BURNERS=8` 50 of 50 green, load peak 68.2 on 22 cores (a first run 26 of 50 red, every one the new test's waiter half reopening the file a fork still held - moved to a file of its own; the 477 T358 test green in all 50).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a look at `ahead` takes a shared lock (Rust and shell) | a look kept is no waiter: the new Rust test and test-l7r-gate.5 (e), each red on the old look | none | none | a retry loop in the test, refused: it would hide the code's false waiter |

### T26 Approach (checklist part A)

1. **The goal, in the world.** A batch's gate is never red on rustc's slot test by load alone, and a taker never reads a look as a build waiting ahead.
2. **The constraints.** 477 T358's rule stands: a waiter's exclusive lock on `ahead` keeps every counted wide slot from other takers; no known regressions (XIII); every new line covered by the crate's own tests (constitution, new Rust code).
3. **Where each comes from.** O: lane-412's red and 483-T25's 2 of 20 under load; G: the brief's "make the test deterministic (no timing race), and confirm the behavior it pins is right; say if the race is in the code".
4. **Do they describe the world here?** Yes: the new test reproduces the kept look deterministically, red on the old code.
5. **The order.** The look split out (`look`) with the old exclusive lock, its test red, then the shared lock, then the shell's look with its case, then the crate run under load, measured 2026-12-12 (make under-load, 5 copies x 10 loops).
6. **The exits.** Green: 50 of 50 under load and the plan review CLEAR. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none: every look at `ahead` is `ahead.rs`'s `held` or `build-slot.sh`'s `_build_slot_ahead_held`; the slot files' own looks (`spare`, `lock_at`) take a slot and stay exclusive.
8. **The budget.** One landing.
9. **Done, measured.** 50 of 50 green under `make under-load` (5 x 10, 8 burners, peak load 68.2), 2026-12-12.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes. The finding: a check's take or a pre-warm read a look as a build waiting ahead and gave up a free wide slot for a poll, and the gate went red at random (lane-412).

**Found and left?** none - `spare`'s and `lock_at`'s looks at a slot file are kept the same way by a fork, so a slot just let go can read held for a poll: documented already at `spare` ("a call looking at that instant may wait a poll more") and harmless, since a slot's look must take the lock to sign it.

**Performance work?** no

**Decided by a measurement?** no


### T25 repair r460 (lane-412's gate red on rustc's slot test, a crate T25 does not touch: the revert aborted, T25 kept)

- **Approach**: nothing of T25 changes. lane-412's gate was red only on `rust cover` over `rust/gate/crates/rustc`, its one failing test `rustc::tests::slot::a_build_waiting_ahead_is_given_the_next_counted_wide_slot` (`slot.rs:605`, "with none ahead a free slot is spare again"; `/diagram/.git/l7r-lane/attempts/lane-412-1.log`). T25 (f8279adcf8) changes no file under `rust/gate/crates/rustc` (`git diff --stat f8279adcf8^ f8279adcf8 -- rust/gate/crates/rustc` empty), and rustc depends on core, tree and shared, not on checks, so its test binary is the same with or without T25. Measured 2026-12-12 on staging 236c69d7df with T25: `make rust-test CRATE=rust/gate/crates/rustc` green (325 of 325), and under `make under-load` (4 copies x 5 loops, 8 burners, load peak 34.8 on 22 cores) 2 of 20 red, both on that same assertion. The test came with 477 T358 (52f1f69935) and flakes under load on its own. So the revert is aborted (`git revert --abort`), T25 stays on staging, and the flake is filed as its own task.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| keep T25, file the flake | the red shown not to be T25's: 2 of 20 under load at staging's tip, on a crate T25 does not touch | none | none | revert T25 for a red it does not cause, refused: the red stays after the revert |

### T25 Approach (checklist part A, repair r460)

1. **The goal, in the world.** The lane is not held on T25 for a red T25 does not cause, and the red is a task of its own.
2. **The constraints.** No known regressions (XIII): T25 changes no rustc code. Never rewrite history: the revert is aborted, not committed.
3. **Where each comes from.** O: lane-412's gate log and `make under-load` on staging 236c69d7df, 2026-12-12; G: the brief's "If they are not T25's, keep T25 (abort the revert), say so with the figures, and file the rustc red as its own task".
4. **Do they describe the world here?** Yes: the same assertion failed in the lane and in this tree, under load, with T25 standing.
5. **The order.** The crate's tests at staging's tip, under load, then the revert aborted, the flake filed, this section.
6. **The exits.** Green: the flake filed and this section's review CLEAR. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask` (a red shown to be T25's is fixed here instead).
7. **The search smell.** none.
8. **The budget.** One hand-in, no code.
9. **Done, measured.** 2 of 20 red under load, measured 2026-12-12 (`make under-load CMD="make rust-test CRATE=rust/gate/crates/rustc FRESH=1 REASON='flake probe'" COPIES=4 LOOPS=5 BURNERS=8`), and no rustc file in T25's diff.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No fix is made here: the failure is shown on staging's tip, T25 standing, under load (2 of 20).

**Found and left?** rustc's slot test races under load. Not fixed here: it is 477 T358's test in a crate this repair does not touch, and the brief sends it to its own task. Filed as T26; lands before none (it blocks the lane on its own, filed BLOCKING).

**Performance work?** no

**Decided by a measurement?** no
