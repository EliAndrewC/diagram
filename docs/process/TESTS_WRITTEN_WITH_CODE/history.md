## An early run that sends signals (2026-12-05, 468 T190)

- **Weighed**: how a test of a signal's target may be shown failing on code that has no guard yet.
- **Taken**: `old_run_sends_no_signal`, after 468 T189's test ended every process in the container at 14:04:14Z and 14:08:04Z.
- **Reopens**: a signal sent by an early run reaching a process its test did not start.

## The early run goes, but for a fault nobody has seen (2026-12-19, 494 T94)

- **Weighed**: whether running the new tests before the code earns its compile, by the GM's test of it (494 `request.md`, 2026-12-19): not
  if it only ever fails as expected, but if it often warns of a fault in the design.
- **Rejected**: keeping the run for every task: it caught one empty test, 489 T99's, for 1 to 3% of builder time.
- **Rejected**: dropping it whole: a fix for a fault never seen would have no proof the fault is real.
- **Taken**: `run_with_the_code` and `unseen_fault_shown_first`, for `why.md`'s reasons; `says_what_it_catches` and
  `no_logic_covered_only` stay from the order it replaced.
- **Reopens**: 2 in 100 landed code tasks with no early run whose tests are found to test nothing, or whose fix did not mend its fault (a
  GUESS: 1 of 33 was seen with the early run in place; no earlier rate was measured).

## An ident of its own (2026-12-25, 528 T47)

- **Weighed**: which decision owns the order of a builder's runs: `CHECK_PROVEN_TO_FIRE`, `COVERAGE_FLOOR_FULL`,
  `DEFECTS_FIXED_WHERE_FOUND`, `CONTAINER_KILL_REFUSED`, or an ident of its own.
- **Rejected**: `CHECK_PROVEN_TO_FIRE`, the nearest: it asks that a check be shown to fire, not when. A test that plants its own fault does
  so in the run made with the code.
- **Rejected**: `COVERAGE_FLOOR_FULL`: it sets how much of the code the tests must run, which this change left alone.
- **Rejected**: `DEFECTS_FIXED_WHERE_FOUND`: it says who mends a fault and when, not how its test is run.
- **Rejected**: `CONTAINER_KILL_REFUSED`, for `old_run_sends_no_signal`: it reads a session's typed commands, not what a test's code sends.
- **Taken**: this ident, each rule as builders are told it today; nothing they are told changed. `old_run_sends_no_signal` stands here
  because it bounds the kept case, and would go with it.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-03-48Z/` - of 1,115 reports, 88 have words on an early run and 1,010 say none; 16 passed over the kept case (528 T104).
    One task line since tells of a test that tests nothing, a test older than the rule.
- **Reopens**: the order of the runs coming to be weighed with what the tests must cover.
