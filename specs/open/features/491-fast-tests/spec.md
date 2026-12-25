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

In its own part: [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md) (split under the md-size bar, 2026-12-16).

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
