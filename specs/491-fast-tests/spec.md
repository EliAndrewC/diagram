# Feature 491: fast tests - test speed the primary focus, the slowest modules first, stopped at the GM's word, then compilation

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-16

**Status**: Open

**Affects**: tooling

**Approved**: the GM, 2026-12-16, "that should be our primary focus at the moment"

**Input**: `request.md` as it stood at ac2905a6ad, four sections: "2026-12-16: test speed the primary focus, stopped by
measurement" (cited here as "the focus"), "2026-12-16: how fast a test should be" (cited as "the thresholds") and "2026-12-16:
the lower-priority build suggestions kept for the reviewer; tests then compilation before other work" (cited as "tests then
compilation"), with its closing "The measurement it starts from", and "2026-12-16: the stopping point is the GM's, and cheap wins
come early" (cited as "the check-ins"). The figures are 477 T624's record,
`docs/records/measurements/2026-12-16/test-speed/results.md` (cited as "the record"). The GM's words cover: test speed as the
primary focus; measuring and refactoring the slowest modules first ("seems like a good idea"); stopping once the tests are "less
of a bottleneck", "based on our measurements", perhaps at "20% of the refactor" for "80% of the benefit"; and tests, then
compilation, both "under control before we move forward on other stuff"; that the stopping point is his, at his periodic
check-ins, before or after the tests stop being the bottleneck ("it's all about, like, trade-offs"); and that an easy
intervention, a newer Rust compiler his example, may be worth doing sooner, "even earlier in the stage when that is not the
bottleneck yet" (the check-ins). These are the coordinating session's, not his words, and are written as its choices: the
slowest modules and suites (read from the record); the refactor's design - a module's decisions read a description of the
repository's state instead of real git and make, its unit tests then running in microseconds with full branch coverage, a few
real-git end-to-end tests kept a module, as reviewer note RN-201 records it (`docs/process/reviewer-notes/part-16.md`) - which he
called "the test refactor that we're talking about" and whose next steps he called "good and sensible" (the focus); what each
landing measures and reports; and the session's settlement, 2026-12-16, of
what his words left open - "under control" is his judgment at his check-ins, informed by each landing's measured before and
after; until he says otherwise this feature's tasks rank after the scheduling policy's measurement class and ahead of other
features' work, not stopping it outright; and a cheap compile win from the suggested list, its saving measured by 477 T655 or a
measurement task filed for it, may land early whatever the current bottleneck.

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
`wait_reply` (489.7 s over 7 tests; 533 s is the crate's sum over its tests of 100 ms or more), whose cost 477 T622
(3b43170c4a) has since removed, taking the crate from 481.94 s to 3.50 s (477 T635 was withdrawn as built by T622,
919ead4879). The record's own module table (lane `runner::run` 325 tests at 1 s or more, 1,048 s, and
the rest) is from its parallel run at load 50-100, not serial.

The hook suites, timed serially by the record's `suite-cases.sh` (its `suites.tsv`): three take longer than lane `snapshot` -
`sync-with-main` 234.6 s, `review-gate` 182.9 s, `land-tooling` 102.6 s; the next, `entry-gate`, 70.7 s. At the correctness
tier, 3,628 suite runs took 57,463 s summed (observed 2026-12-16, jq over `t1-t0` of every check-tier `src=hooks step=suite`
line in `/diagram/.git/l7r-events/*.jsonl`, 2026-12-09T00Z to 2026-12-16T16Z; the record's 2,453 runs and 38,569 s count fewer
lines), their slow cases "the git-world cost of the Rust tests, in shell" (the record).

## Scope

In: the slowest test modules and hook suites refactored first, in the order of their serial seconds (US1); each module's landing
measured before and after and reported to the GM (US2); the stop at the GM's word, at his check-ins (US3); compilation after the
tests, a cheap compile win early, this feature's tasks ranked ahead of other features' work (US4).

Out: the thresholds the GM proposed (a test's norm under 1 ms, 10 ms already slow, a one-time review of a test over 1 ms when it
is written) and the write-time check of a test's time - the process reviewer's to weigh (RN-195, RN-201), as the GM asked ("this
does seem like a good thing to pass along to our process reviewer notes", the thresholds); a refactor that needs a bar for its own
unit tests cites his words as a measure, not a gate. 477 T647's fast-test tier, moving slow tests to validation, held for the
GM's ruling. 477 T642's (the lane's stand-in gate's real sleep), 477's task. The GM's "the other things which you're not filing
as tasks ... I still would like to be captured somehow" (tests then compilation): carried by RN-202
(`docs/process/reviewer-notes/part-16.md`), already filed, not this feature's work.
Compilation's levers (477 T655 measures them; US4's later amendment), but for a cheap one US4 scenario 2 lets land early.
"Every single unit test under one millisecond" (the GM: "we don't need to fully implement the most complete version", the
focus).

## User Scenarios & Testing

### User Story 1 - The slowest modules decide from a description of the repository (Priority: P1)

The GM: "measuring and refactoring the slowest modules first seems like a good idea" (the focus), and "I strongly suspect that
our tests could be made mostly 10 to 100 times faster while still accomplishing the same thing" (the thresholds); "right now, the
low-hanging fruit or the biggest intervention is clearly still the unit tests, because so many of those tests are so expensive"
(the check-ins).

**Acceptance Scenarios**:

1. **Given** a Rust module (US1 scenario 5), **When** it is refactored, **Then** its decisions are made on a description of the
   repository's state - a struct of its branches, commits and files, and what each `make` it runs returned - and return what to
   do; the code that runs `git` and `make` reads the state into the description and carries out the decision (the session's
   design; which decisions and the description's fields are the plan's, module by module).
2. **Given** a refactored Rust module, **When** its unit tests run, **Then** each builds its description in memory and runs no `git`
   or `make` subprocess, and together they cover every branch of the module's decision code (the session's "full branch
   coverage"; the workspace's coverage run, `cargo llvm-cov`, holds a crate's lines at 100%, so how branches are shown is the
   plan's). "Microseconds" is the session's expectation, measured (US2), not a gate.
3. **Given** a refactored Rust module, **Then** a few real-git end-to-end tests are kept for the cases its `git`- and `make`-running
   side needs, each named in the plan with why no description can stand in for it, and marked apart from the unit tests (the
   plan's how; GUESS: `KEPT_E2E` = 5 at most a module). They run where the module's tests run today until the GM rules where
   they run (477 T647's question, held for him).
4. **Given** a git-world test the refactor removes, **Then** the plan names the unit test or kept end-to-end test that checks
   its decision, so the module still checks what it checked ("while still accomplishing the same thing", the thresholds), and the
   module's behavior is unchanged.
5. **Given** the search space - every Rust test binary's modules and every `tests/hooks/test-*.sh` suite, "module" below meaning
   either - **Then** each module is begun as the slowest not yet refactored by serial seconds in the census taken before it (US2
   scenario 5), a suite's serial wall beside a Rust module's serial seconds, one at a time, until the GM stops the work (US3; the
   session's reading of "the slowest modules first"). At the record's figures the order begins lane `runner::run` 473 s, land
   `hand_in` 268 s, `sync-with-main` 235 s, `review-gate` 183 s, land `file_staged` 130 s, `land-tooling` 103 s, lane `snapshot`
   92 s. Scenarios 1-3's design is a Rust module's; how a suite is refactored is the plan's, scenario 4 holding for it alike.

### User Story 2 - Each landing measured before and after (Priority: P1)

The GM: "that will be based on our measurements, presumably" (the focus).

**Acceptance Scenarios**:

1. **Given** a module about to be refactored, **When** its work begins, **Then** its serial seconds are the census's that picked
   it (scenario 5), and the correctness tier's test-side minutes (as scenario 3 groups them) over the `WINDOW_D` days before
   are read from the event log's `Phase` lines as the record reads them, summed over every tier run and over the runs holding
   the module's crate (or running its suite) apart (the tier runs only the crates a change touches; GUESS: `WINDOW_D` = 2).
2. **Given** that module's refactor landed, **When** `WINDOW_D` days of tier runs have followed it, **Then** the same two are
   measured again, and the before, the after and the difference are written in a record under `docs/records/measurements/`.
3. **Given** the first module not yet begun, **Then** a baseline is measured once: the tier's minutes split by every step its
   check-tier `Phase` lines carry in the `WINDOW_D` days before - the steps listed by `grep -h '"make":"check-tier"'
   /diagram/.git/l7r-events/*.jsonl | jq -r 'select(.t0 >= "<window start>") | .step' | sort | uniq -c` (observed 2026-12-16
   from 2026-12-14: `build`, `guard-cases`, `slot-small`, `slot-tell`, `slot-wait`, `suite`, `test`, `tool-build`), no fixed list
   - grouped test-side (`test`, `suite`, `guard-cases`; a run's `test` step is its longest `step=test` line, as the record takes
   it) and build-side (`build`, `tool-build`, `slot-wait` and the rest), in the same record directory.
4. **Given** a landing measured (scenario 2), **Then** its record also carries the tier's step split (scenario 3's) over the same
   `WINDOW_D` days, test-side beside build-side, so the GM sees whether the tests are still the tier's bottleneck (the session's
   reading of "the tier's bottleneck", the check-ins).
5. **Given** a module to pick - the first, and each later one - **Then** a census is taken first over the whole search space (US1
   scenario 5) by the record's method: each Rust test alone (`run-binaries.sh`, `tests-tsv.sh`: libtest's `--report-time`,
   `--test-threads=1`, the record's environment) summed by module, and each suite serially (`suite-cases.sh`), the host's load
   written beside it, in the same record directory.

### User Story 3 - The stop is the GM's, at his check-ins (Priority: P1)

The GM: "once we get the tests down to something that makes them less of a bottleneck, then that might be the point at which we
can stop, which might mean that we only need to do 20% of the refactor in order to get 80% of the benefit ... But we'll see, and
that will be based on our measurements, presumably" (the focus), and "I will be checking in periodically to see how things are
going, and we might stop before tests have stopped being the tier's bottleneck or the bottleneck of the process generally. Or we
might wait until that has happened before we stop working on tests ... because it's all about, like, trade-offs" (the
check-ins).

**Acceptance Scenarios**:

1. **Given** a landing's record (US2 scenarios 2 and 4), **Then** it is reported to the GM at his next check-in; no measured
   figure stops or continues the work on its own, and when he checks in is his.
2. **Given** the GM's word to stop the test work, **Then** no further module's refactor is begun, and his word is recorded in
   request.md; the record names any module in work and how far it has got, and whether it is finished is his to say at that
   check-in.
3. **Given** no such word, **Then** the work goes on module by module (US1 scenario 5).

### User Story 4 - Then compilation, a cheap win early, ranked ahead of other features' work (Priority: P2)

The GM: "because tests are currently the bottleneck, we should focus on tests. But then as time goes on, compilation will be a
larger percentage of the time that we spend, and then it makes more sense to focus on that. And I think that we want to get both
tests and compilation under control before we move forward on other stuff" (tests then compilation), and "updating Rust and
using a newer compiler might produce significant speed-ups and be really easy, because it might not require much in the way of
code changes, such that that would be worth doing sooner, even earlier in the stage when that is not the bottleneck yet" (the
check-ins).

**Acceptance Scenarios**:

1. **Given** the GM's word stopping the test work (US3 scenario 2), **Then** compilation is this feature's next work, by a later
   amendment drafted from 477 T655's measurement and measured landing by landing as US2's are; whether tests and compilation are
   "under control" is his judgment at his check-ins, informed by each landing's measured before and after (the session's
   settlement); this spec names none of compilation's levers.
2. **Given** a lever from the suggested list (489 `request.md`, "Rust build suggestions from another system") with a measured
   saving, measured by 477 T655 or by a measurement task filed for it, and a change that does "not require much in the way of
   code changes" (the check-ins; a newer Rust toolchain his example), **Then** it may land before the test work stops, whatever
   the current bottleneck, by an amendment naming it, its measured saving and why its change is small (T655 itself changes
   nothing); its landing is measured before and after as US2's are. No size bar is set: the amendment states why the change is
   small and its review rules it (the session's choice).
3. **Given** this feature open, **Then**, until the GM says otherwise, its tasks rank after the scheduling policy's measurement
   class (477 T649, open at this writing: every `KIND=measurement` task and any box tagged `[measurement]`) and ahead of other
   features' work, which is not stopped outright (the session's settlement of "before we move forward on other stuff", tests then
   compilation, and "that should be our primary focus at the moment", the focus; how they rank is the plan's).

### Edge Cases

- A module whose slow tests cost something other than git - a real sleep or timeout, a fixture build - comes next by measure
  (US1 scenario 5): its refactor is the plan's, the description design where its cost is a subprocess.
- A tier figure moves with the host's load (the record's contention: a test's parallel time over its serial time, p90 2.1x at
  load 12-29, 8.0x at load 50-100); each measurement carries its load, and a comparison across loads is said as such.
- A refactor that changes what a module does is not this feature's: a difference the kept end-to-end tests or the gate find is
  fixed in the refactor before it lands.

## Requirements

- **FR-001**: Each refactored Rust module makes its decisions on a description of the repository's state, and its unit tests run no
  `git` or `make` subprocess (US1 scenarios 1-2).
- **FR-002**: A refactored Rust module's unit tests cover every branch of its decision code, measured (US1 scenario 2).
- **FR-003**: A refactored Rust module keeps at most `KEPT_E2E` real-git end-to-end tests, each named with its reason, run where its
  tests run today (US1 scenario 3).
- **FR-004**: Each git-world test a refactor removes is named against the test that now checks its decision; the module's
  behavior is unchanged (US1 scenario 4).
- **FR-005**: Modules - Rust test modules and hook suites - are begun one at a time, each the slowest not yet refactored by serial
  seconds in a whole-workspace census taken before it, until the GM stops the work (US1 scenario 5, US2 scenario 5).
- **FR-006**: Each module's landing is measured before and after - its tests' serial seconds and the tier's test minutes, with
  the tier's split by the steps its `Phase` lines carry, test-side and build-side - and a baseline split is measured before the
  first, each written in a record (US2).
- **FR-007**: The test work stops at the GM's word, at his check-ins, each landing's record reported to him; no measured figure
  stops or continues it on its own; once he stops it no further module is begun, and a module in work is his to rule on (US3).
- **FR-008**: Compilation follows the test work by a later amendment from 477 T655's measurement, until the GM judges both under
  control; until he says otherwise this feature's tasks rank after the scheduling policy's measurement class and ahead of other
  features' work, not stopping it (US4 scenarios 1 and 3).
- **FR-009**: A compile lever from the suggested list, its saving measured by 477 T655 or a measurement task filed for it, whose
  change is small, may land before the test work stops, by an amendment naming
  its measured saving, its landing measured before and after (US4 scenario 2).

## Success Criteria

- **SC-001** (FR-001, FR-002): each refactored Rust module's unit tests, its kept end-to-end tests left out, pass with `git` and
  `make` absent from `PATH`, and its decision code is shown covered at every branch.
- **SC-002** (FR-003, FR-004): the plan's section for each module names each kept end-to-end test (a Rust module's) with its
  reason and each removed test or suite case with the test that now checks its decision.
- **SC-003** (FR-006): each module's landing has its record of before and after - serial seconds, the tier's test-side minutes
  and its split by the steps its `Phase` lines carry, test-side beside build-side, each with its load - and the baseline's split
  is recorded before the first refactor lands; no target is set.
- **SC-004** (FR-005, FR-007): each module begun, Rust module or hook suite, was the slowest not yet refactored in the census taken
  before it, none is begun after the GM's word to stop, and each landing's record was reported to him at a check-in.
- **SC-005** (FR-008, FR-009): once the GM stops the test work, the compilation amendment is drafted from 477 T655's measurement;
  a compile lever from the suggested list landed before then has its amendment, naming its measured saving (T655's or a
  measurement task's filed for it), and its record of before and after.
- **SC-006** (FR-008): once 477 T649's measurement class stands, `make builder-next` offers this feature's open tasks after that
  class's and before other features'; until then, ahead of other features'.

## Review history

- 2026-12-16, round 1: CHANGES REQUIRED, 7 items (hook suites in the order; module in work his; step split as logged; census
  before each pick; reviews crate's real ground; lever from suggested list; RN-202 carries the rest), applied.
- 2026-12-16, round 2: CHANGES REQUIRED, 4 items (Input lever from suggested list; Rust module in FR-001-003; suite tier figure
  re-counted; lint's last date), applied.
- 2026-12-16, round 3: FAITHFUL.

## Assumptions

- The record's method can be run again as it stands (its `run-binaries.sh`, `tests-tsv.sh` and
  `suite-cases.sh`); 477 T647's `measure` subcommand is not needed first.
- The tier's check-tier `Phase` lines carry each step it runs, so US2 scenario 3's split, read from them, covers the tier; no
  check-tier line has carried `lint` since 2026-12-08 (the newest `t0` 2026-12-08T11:55Z).
