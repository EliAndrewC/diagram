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

**The close, 2026-12-26**: `request.md`, "2026-12-26: compiling moves out, the test work stops, 491 closes" (cited as "the
close"). His words: "For 491 we can move compiling out of the feature into standalone tasks", and "and yes 491 can close in the
manner you describe", his answer to the session's question whether to stop reworking tests here, which said that the last
measurement and the leftover test work move out into standalone tasks. Each requirement below keeps its wording as written on
2026-12-16; an "At the close" line under it says what became of it. Which task holds what is the session's choice.
The files `t09-results.md`, `t10-results.md` and `t79-results.md` named there are in `docs/records/measurements/2026-12-17/491-runner-run/`.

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
At the close, compilation is out of scope: standalone tasks hold it (FR-008, FR-009).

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
  - At the close: not met in full for lane `runner::run`. At T09's run of 2026-12-26 five of its 661 unit tests still started
    `git` or `make` (`t09-results.md`); S1354 has since moved one to a git held in memory, and S1903 holds the four left. The
    tests of the two map crates (`rust/building_maps`, `rust/phases`) were not begun; S1723 holds them.
- **FR-002**: A refactored Rust module's unit tests cover every branch of its decision code, measured (US1 scenario 2).
  - At the close: not met. In lane `runner::run` 187 of 1,772 branch arms are reached by no unit test, 129 in `lane_snapshot` and
    58 in `lane_batch` (`t09-results.md`); S1905 holds them. For the modules of T27 to T72 the figure is not measured, but for
    T58's (T79, `t79-results.md`); S1932 takes it, not before 2026-12-28T10:44Z, and T25's with the others.
    T25's is for the Rust half, `last_run_hooks`, alone: most of what its tests ask is decided in the shell script
    `scripts/gates/last-run.sh`, which `llvm-cov` does not measure.
- **FR-003**: A refactored Rust module keeps at most `KEPT_E2E` real-git end-to-end tests, each named with its reason, run where its
  tests run today (US1 scenario 3).
  - At the close: not met in full. Lane `runner::run` keeps its five, and 16 more real-git tests stand outside them (observed
    2026-12-26, method: `#[test]` lines counted by file: `ahead` 11, `held_out` 2, `rows_again` 3); S1903 holds those. Six `e2e`
    test modules hold more than five tests (observed 2026-12-26, method: `#[test]` lines counted by `e2e` module): `held_git` 26,
    `land_hand_in`'s `confirmed` 7, and 6 each in `task_add`, `land_carry`'s `carry`, `lane_snapshot`'s `snapshot::red` and
    `lane_batch`'s `fixup_carry`. S1483 holds the sixth tests of `snapshot::red` (S1903's note names it too) and of
    `fixup_carry`; no task holds the other four modules'.
- **FR-004**: Each git-world test a refactor removes is named against the test that now checks its decision; the module's
  behavior is unchanged (US1 scenario 4).
  - At the close: lane `runner::run`'s map is complete (491 T09, `plan/map-runner-run.tsv`). The later tasks' own lists, in their
    plan sections and in `kept-slow/T<n>.tsv`, were not read again for the close, so nothing is claimed of them here.
- **FR-005**: Modules - Rust test modules and hook suites - are begun one at a time, each the slowest not yet refactored by serial
  seconds in a whole-workspace census taken before it, until the GM stops the work (US1 scenario 5, US2 scenario 5).
  - At the close: kept for the first module, lane `runner::run`, alone. T24's census then filed every other Rust test over the
    GM's bar, the map crates' left out, as T25 and T27 to T72, on his words of 2026-12-21 ("I wouldn't limit it to the slowest 20", and
    his bar in `request.md`'s section marked RN-223), and no census was taken between them. No hook suite was
    refactored; S1933 holds the suites.
- **FR-006**: Each module's landing is measured before and after - its tests' serial seconds and the tier's test minutes, with
  the tier's split by the steps its `Phase` lines carry, test-side and build-side - and a baseline split is measured before the
  first, each written in a record (US2).
  - At the close: the baseline was measured, and lane `runner::run`'s tests one at a time took 488.5 s before and 319.5 s after
    (observed 2026-12-26, method: `t10-results.md`, each test alone, the before 2026-12-17's). The tier's after is not
    measured. The figures standing now are interim, from the two days that end at the module's last landing: test-side 572 to 222
    minutes, build-side 958 to 1,771 (observed 2026-12-26, method: `t10-sides.py` over the check tier's `Phase` lines).
    S1932 takes the last reading, for `runner::run`, for T25 and for T27 to T72, not before 2026-12-28T10:44Z.
- **FR-007**: The test work stops at the GM's word, at his check-ins, each landing's record reported to him; no measured figure
  stops or continues it on its own; once he stops it no further module is begun, and a module in work is his to rule on (US3).
  - At the close: his word is given, "and yes 491 can close in the manner you describe" (the close). This feature begins no further
    module, and none is in work.
- **FR-008**: Compilation follows the test work by a later amendment from 477 T655's measurement, until the GM judges both under
  control; until he says otherwise this feature's tasks rank after the scheduling policy's measurement class and ahead of other
  features' work, not stopping it (US4 scenarios 1 and 3).
  - At the close: compilation has left the feature, on the GM's words ("we can move compiling out of the feature into standalone
    tasks", the close), and no amendment follows here. S1934 holds the promotion's own build minutes and their peak memory; its
    table goes to the GM, who judges whether compiling is under control. S1516, S1749, S1811, S1721 and S1917 hold the open readings
    of what is compiled again, the shared cache and the waits for a compiler place; S1927 holds the look every four hours. S148 and
    S1906 are done. The feature's rank ends with the feature.
- **FR-009**: A compile lever from the suggested list, its saving measured by 477 T655 or a measurement task filed for it, whose
  change is small, may land before the test work stops, by an amendment naming
  its measured saving, its landing measured before and after (US4 scenario 2).
  - At the close: it leaves with FR-008, to the same standalone tasks. No lever landed under it: those that landed meanwhile, 477
    T691's opt-level 0 among them, were other features' and standalone tasks, so no amendment was written here.

## Success Criteria

- **SC-001** (FR-001, FR-002): each refactored Rust module's unit tests, its kept end-to-end tests left out, pass with `git` and
  `make` absent from `PATH`, and its decision code is shown covered at every branch.
  - At the close: not met. At T09's run of 2026-12-26, 656 of lane `runner::run`'s 661 unit tests passed so, and 187 of its branch
    arms are not reached; S1903 and S1905 hold these, S1932 the other modules' branch figures.
- **SC-002** (FR-003, FR-004): the plan's section for each module names each kept end-to-end test (a Rust module's) with its
  reason and each removed test or suite case with the test that now checks its decision.
  - At the close: met for lane `runner::run`'s map and its five kept tests; the rest as FR-003 and FR-004 say.
- **SC-003** (FR-006): each module's landing has its record of before and after - serial seconds, the tier's test-side minutes
  and its split by the steps its `Phase` lines carry, test-side beside build-side, each with its load - and the baseline's split
  is recorded before the first refactor lands; no target is set.
  - At the close: the baseline's split is recorded; the after is interim, and S1932 takes the last reading (FR-006).
- **SC-004** (FR-005, FR-007): each module begun, Rust module or hook suite, was the slowest not yet refactored in the census taken
  before it, none is begun after the GM's word to stop, and each landing's record was reported to him at a check-in.
  - At the close: the census order held for the first module alone (FR-005). None is begun here after his word. The figures put to
    him were FR-006's interim ones, not a record for each landing.
- **SC-005** (FR-008, FR-009): once the GM stops the test work, the compilation amendment is drafted from 477 T655's measurement;
  a compile lever from the suggested list landed before then has its amendment, naming its measured saving (T655's or a
  measurement task's filed for it), and its record of before and after.
  - At the close: no longer this feature's to meet, and not claimed as met. The amendment is not drafted; the standalone tasks
    FR-008 names hold compilation.
- **SC-006** (FR-008): once 477 T649's measurement class stands, `make builder-next` offers this feature's open tasks after that
  class's and before other features'; until then, ahead of other features'.
  - At the close: it ends with the feature. The session takes the feature's rank out when it closes, and the standalone tasks rank by
    the scheduling policy as any other.

## Review history

- 2026-12-16, round 1: CHANGES REQUIRED, 7 items (hook suites in the order; module in work his; step split as logged; census
  before each pick; reviews crate's real ground; lever from suggested list; RN-202 carries the rest), applied.
- 2026-12-16, round 2: CHANGES REQUIRED, 4 items (Input lever from suggested list; Rust module in FR-001-003; suite tier figure
  re-counted; lint's last date), applied.
- 2026-12-16, round 3: FAITHFUL.
- 2026-12-26, round 1 (the close): CHANGES REQUIRED, 4 items (T25's reading gets a holder; 16 real-git tests, S1903's sixth; five
  starting git dated; `kept-slow/` lists named), applied.
- 2026-12-26, round 2 (the close): CHANGES REQUIRED, 2 items (S1483 holds two sixth tests; a dated note in `plan/m1-runner-run.md`),
  applied.
- 2026-12-26, round 3 (the close): FAITHFUL.

## Assumptions

- The record's method can be run again as it stands (its `run-binaries.sh`, `tests-tsv.sh` and
  `suite-cases.sh`); 477 T647's `measure` subcommand is not needed first.
- The tier's check-tier `Phase` lines carry each step it runs, so US2 scenario 3's split, read from them, covers the tier; no
  check-tier line has carried `lint` since 2026-12-08 (the newest `t0` 2026-12-08T11:55Z).
