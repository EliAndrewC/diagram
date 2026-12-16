# Feature 491: fast tests - test speed the primary focus, the slowest modules first, stopped by measurement, then compilation

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-16

**Status**: Open

**Affects**: tooling

**Approved**: the GM, 2026-12-16, "that should be our primary focus at the moment"

**Input**: `request.md` as it stood at 0e7408b9d3, three sections: "2026-12-16: test speed the primary focus, stopped by
measurement" (cited here as "the focus"), "2026-12-16: how fast a test should be" (cited as "the thresholds") and "2026-12-16:
the lower-priority build suggestions kept for the reviewer; tests then compilation before other work" (cited as "tests then
compilation"), with its closing "The measurement it starts from". The figures are 477 T624's record,
`docs/records/measurements/2026-12-16/test-speed/results.md` (cited as "the record"). The GM's words cover: test speed as the
primary focus; measuring and refactoring the slowest modules first ("seems like a good idea"); stopping once the tests are "less
of a bottleneck", "based on our measurements", perhaps at "20% of the refactor" for "80% of the benefit"; and tests, then
compilation, both "under control before we move forward on other stuff". These are the coordinating session's, not his words,
and are written as its choices: the four modules (read from the record); the refactor's design - a module's decisions read a
description of the repository's state instead of real git and make, its unit tests then running in microseconds with full branch
coverage, a few real-git end-to-end tests kept a module, as reviewer note RN-201 records it
(`docs/process/reviewer-notes/part-16.md`) - which he called "the test refactor that we're talking about" and whose next steps he
called "good and sensible" (the focus); what each landing measures; and the stop's reading as the tier's test step below its other
costs.

## Why

The GM: "every single change that we make is essentially bottlenecked today on our tests being slow", and "making our tests
faster is going to yield such enormous speed up on all of our ability to iterate on everything" (the focus). The record: 9,507
Rust tests take 2,790 s serial; the 2,969 at 100 ms or more take 2,665 s of it (96%), most of them "git worlds" - a bare origin,
a clone and worktrees built with `git` subprocesses, the code under test running real `git` and `make` against a stand-in
Makefile. The 6,538 under 100 ms take 125 s. At the correctness tier over 7.3 days, the 959 test steps that did not hold the
reviews crate took a mean of 22 s, p50 12 s, p90 53 s (the record; 477 T622 has since taken the reviews crate from 482 s to
3.5 s, request.md).

The four modules with the most serial seconds in tests of 100 ms or more (observed 2026-12-16, method: the `serial_s` column of
the record's `tests-over-100ms.tsv` summed by test-path prefix): lane `runner::run` 358 tests, 473 s; land `hand_in` 158 tests,
268 s; land `file_staged` 104 tests, 130 s; lane `snapshot` (`rust/gate/crates/lane/src/snapshot`, not `runner/run/snapshot`)
103 tests, 92 s - 963 s of the 2,665 s. Grouped the same way over every module, no other passes 92 s but the reviews crate's
(533 s, its one 480 s test 477 T635's). The record's own module table (lane `runner::run` 325 tests at 1 s or more, 1,048 s, and
the rest) is from its parallel run at load 50-100, not serial.

## Scope

In: the slowest test modules refactored first, the four above in the order of their serial seconds (US1); each module's landing
measured before and after (US2); a stopping rule set by measurement (US3); compilation after the tests, both ahead of other work
(US4).

Out: the thresholds the GM proposed (a test's norm under 1 ms, 10 ms already slow, a one-time review of a test over 1 ms when it
is written) and the write-time check of a test's time - the process reviewer's to weigh (RN-195, RN-201), as the GM asked ("this
does seem like a good thing to pass along to our process reviewer notes", the thresholds); a refactor that needs a bar for its own
unit tests cites his words as a measure, not a gate. 477 T647's fast-test tier, moving slow tests to validation, held for the
GM's ruling. 477 T635's (the reviews crate's real 160 s wait) and T642's (the lane's stand-in gate's real sleep), 477's tasks.
Compilation's levers (477 T655 measures them; US4's later amendment). "Every single unit test under one millisecond" (the GM: "we
don't need to fully implement the most complete version", the focus).

## User Scenarios & Testing

### User Story 1 - The slowest modules decide from a description of the repository (Priority: P1)

The GM: "measuring and refactoring the slowest modules first seems like a good idea" (the focus), and "I strongly suspect that
our tests could be made mostly 10 to 100 times faster while still accomplishing the same thing" (the thresholds).

**Acceptance Scenarios**:

1. **Given** one of the four modules, **When** it is refactored, **Then** its decisions are made on a description of the
   repository's state - a struct of its branches, commits and files, and what each `make` it runs returned - and return what to
   do; the code that runs `git` and `make` reads the state into the description and carries out the decision (the session's
   design; which decisions and the description's fields are the plan's, module by module).
2. **Given** a refactored module, **When** its unit tests run, **Then** each builds its description in memory and runs no `git`
   or `make` subprocess, and together they cover every branch of the module's decision code (the session's "full branch
   coverage"; the workspace's coverage run, `cargo llvm-cov`, holds a crate's lines at 100%, so how branches are shown is the
   plan's). "Microseconds" is the session's expectation, measured (US2), not a gate.
3. **Given** a refactored module, **Then** a few real-git end-to-end tests are kept for the cases its `git`- and `make`-running
   side needs, each named in the plan with why no description can stand in for it, and marked apart from the unit tests (the
   plan's how; GUESS: `KEPT_E2E` = 5 at most a module). They run where the module's tests run today until the GM rules where
   they run (477 T647's question, held for him).
4. **Given** a git-world test the refactor removes, **Then** the plan names the unit test or kept end-to-end test that checks
   its decision, so the module still checks what it checked ("while still accomplishing the same thing", the thresholds), and the
   module's behavior is unchanged.
5. **Given** the four, **Then** they are begun in the order of their serial seconds measured before the first (US2 scenario 1);
   at the record's figures that is lane `runner::run`, land `hand_in`, land `file_staged`, lane `snapshot`. **When** the four are
   landed and the stop (US3) is not reached, **Then** the next module by the same measure is refactored the same way, one at a
   time, until it is (the session's reading of "the slowest modules first").

### User Story 2 - Each landing measured before and after (Priority: P1)

The GM: "that will be based on our measurements, presumably" (the focus).

**Acceptance Scenarios**:

1. **Given** a module about to be refactored, **When** its work begins, **Then** its tests' serial seconds are measured by the
   record's method (each test alone, libtest's `--report-time`, `--test-threads=1`, the record's environment, the host's load
   written beside it), and the correctness tier's test minutes (its `test` and `suite` steps, as US3 reads them) over the
   `WINDOW_D` days before are read from the event log's `Phase` lines as the record reads them, summed over every tier run and
   over the runs holding the module's crate apart (the tier runs only the crates a change touches; GUESS: `WINDOW_D` = 2).
2. **Given** that module's refactor landed, **When** `WINDOW_D` days of tier runs have followed it, **Then** the same two are
   measured again, and the before, the after and the difference are written in a record under `docs/records/measurements/`.
3. **Given** the first module not yet begun, **Then** a baseline is measured once: the tier's minutes split by step - `test` (a
   run's test step is its longest `step=test` line, as the record takes it), `suite`, `build`, `slot-wait` and `lint` - summed
   over the `WINDOW_D` days before, in the same record directory.

### User Story 3 - The stop, set by measurement (Priority: P1)

The GM: "once we get the tests down to something that makes them less of a bottleneck, then that might be the point at which we
can stop, which might mean that we only need to do 20% of the refactor in order to get 80% of the benefit ... But we'll see, and
that will be based on our measurements, presumably" (the focus).

**Acceptance Scenarios**:

1. **Given** the baseline and each landing's measurement (US2), **When** either holds - the tier's test minutes (its `test` and
   `suite` steps, the Rust tests and the hook suites) are below its other minutes (`build`, `slot-wait` and `lint`) summed over
   `WINDOW_D` days, or the last landing's measured saving in the tier's test minutes is under `STOP_SAVING_MIN` a day - **Then**
   the stop is reached (the session's reading of "less of a bottleneck"; GUESS: `STOP_SAVING_MIN` = 5, the level under which the
   record files no lever).
2. **Given** the stop reached, **Then** no further module's refactor is begun, one in work is finished, and the session reports
   the figures to the GM; his word on going on or stopping is recorded in request.md.
3. **Given** the baseline already meets the stop, **Then** it is reported to the GM before the first refactor is begun.

### User Story 4 - Then compilation, both before other work (Priority: P2)

The GM: "because tests are currently the bottleneck, we should focus on tests. But then as time goes on, compilation will be a
larger percentage of the time that we spend, and then it makes more sense to focus on that. And I think that we want to get both
tests and compilation under control before we move forward on other stuff" (tests then compilation).

**Acceptance Scenarios**:

1. **Given** the stop reached (US3), **Then** compilation is this feature's next work, by a later amendment drafted from 477
   T655's measurement, with its own stop set by measurement; this spec names none of its levers.
2. **Given** this feature open, **Then** its work is the primary focus ("that should be our primary focus at the moment", the
   focus): its tasks are taken ahead of other features' tasks (the plan's how).

### Edge Cases

- A module whose slow tests cost something other than git - a real sleep or timeout, a fixture build - comes next by measure
  (US1 scenario 5): its refactor is the plan's, the description design where its cost is a subprocess.
- A tier figure moves with the host's load (the record's contention: a test's parallel time over its serial time, p90 2.1x at
  load 12-29, 8.0x at load 50-100); each measurement carries its load, and a comparison across loads is said as such.
- A refactor that changes what a module does is not this feature's: a difference the kept end-to-end tests or the gate find is
  fixed in the refactor before it lands.

## Requirements

- **FR-001**: Each refactored module makes its decisions on a description of the repository's state, and its unit tests run no
  `git` or `make` subprocess (US1 scenarios 1-2).
- **FR-002**: A refactored module's unit tests cover every branch of its decision code, measured (US1 scenario 2).
- **FR-003**: A refactored module keeps at most `KEPT_E2E` real-git end-to-end tests, each named with its reason, run where its
  tests run today (US1 scenario 3).
- **FR-004**: Each git-world test a refactor removes is named against the test that now checks its decision; the module's
  behavior is unchanged (US1 scenario 4).
- **FR-005**: Modules are begun in the order of their measured serial seconds, the four first, then the next by the same measure,
  until the stop (US1 scenario 5).
- **FR-006**: Each module's landing is measured before and after - its tests' serial seconds and the tier's test minutes -
  and a baseline split of the tier's steps is measured before the first, each written in a record (US2).
- **FR-007**: The stop is reached by the measured rule of US3 scenario 1; once reached no further module is begun and the GM has
  the figures (US3).
- **FR-008**: Compilation follows the tests by a later amendment from 477 T655's measurement; this feature's tasks are taken ahead
  of other features' (US4).

## Success Criteria

- **SC-001** (FR-001, FR-002): each refactored module's unit tests, its kept end-to-end tests left out, pass with `git` and
  `make` absent from `PATH`, and its decision code is shown covered at every branch.
- **SC-002** (FR-003, FR-004): the plan's section for each module names each kept end-to-end test with its reason and each
  removed test with the test that now checks its decision.
- **SC-003** (FR-006): each module's landing has its record of before and after - serial seconds and the tier's test minutes,
  each with its load - and the baseline's step split is recorded before the first refactor lands; no target is set.
- **SC-004** (FR-005, FR-007): each module begun was the slowest by the measure then current, and no module is begun after a
  measurement meeting the stop; the GM has that measurement.
- **SC-005** (FR-008): once the stop is reached, the compilation amendment is drafted from 477 T655's measurement.

## Review history

## Assumptions

- The record's method can be run again as it stands (its `run-binaries.sh` and `tests-tsv.sh`); 477 T647's `measure` subcommand
  is not needed first.
- The event log's `Phase` lines keep the steps US2 scenario 3 names.
