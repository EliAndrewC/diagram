## An early run that sends signals (2026-12-05, 468 T190)

- **Weighed**: running such a test on the old code with any pid, as 468 T189's was, or only with the pids of children it started.
  468 T190 records no other option.
- **Taken**: `old_run_sends_no_signal`, for `why.md`'s reason; 468 T189's test, 14:04:14Z and 14:08:04Z.
- **Reopens**: a signal sent by an early run reaching a process its test did not start.

## The early run goes, but for a fault nobody has seen (2026-12-19, 494 T94)

- **Weighed**: whether running the new tests before the code earns its compile, by the GM's test of it (494 `request.md`,
  2026-12-19): not if it only ever fails as expected, but if it often warns of a fault in the design.
- **Rejected**: keeping the run for every task: it caught one empty test, 489 T99's, against an estimated 1 to 3% of builder time
  saved without it (`measurements/2026-12-19/red-first/results.md`).
- **Rejected**: dropping it whole: a fix for a fault never seen would have no proof the fault is real.
- **Taken**: `run_with_the_code` and `unseen_fault_shown_first`, for `why.md`'s reasons; `says_what_it_catches` and
  `no_logic_covered_only` stay from the order it replaced. Answers RN-215 with `run_with_the_code`.
  Answers RN-215 with `unseen_fault_shown_first`.
- **Reopens**: 2 in 100 landed code tasks with no early run whose tests are found to test nothing, or whose fix did not mend its fault (a
  GUESS: 1 of 33 was seen with the early run in place; no earlier rate was measured).

## An ident of its own (2026-12-25, 528 T47)

- **Weighed**: which decision owns the order of a builder's runs: `CHECK_PROVEN_TO_FIRE`, `COVERAGE_FLOOR_FULL`,
  `DEFECTS_FIXED_WHERE_FOUND`, `CONTAINER_KILL_REFUSED`, or an ident of its own.
- **Rejected**: `CHECK_PROVEN_TO_FIRE`, the nearest: it asks that a check be shown to fire, not when. A test that plants its own
  fault does so in the run made with the code.
- **Rejected**: `COVERAGE_FLOOR_FULL`: it sets how much of the code the tests must run, which this change left alone.
- **Rejected**: `DEFECTS_FIXED_WHERE_FOUND`: it says who mends a fault and when, not how its test is run.
- **Rejected**: `CONTAINER_KILL_REFUSED`, for `old_run_sends_no_signal`: it reads a session's typed commands, not what a test's code
  sends.
- **Taken**: this ident, each rule as builders are told it, with one clause added: that reading a fault in the code is not seeing it
  happen. That is this ident's reading of 494 T94's "has not seen happen, in a log, a transcript or a run". The builders' files did
  not spell it out until 528 T104, the entry on it here. `old_run_sends_no_signal` stands here because it bounds the kept case, and
  would go with it.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-03-48Z/` - of 1,115 reports, 88 have words on an early run and 1,010 say none; 16 passed
    over the kept case, 3 of them saying the run was owed (528 T104). One task line since tells of a test that tests nothing, a test
    older than the rule.
- **Reopens**: the order of the runs coming to be weighed with what the tests must cover.

## A fault only read in the code (2026-12-25, 528 T104)

- **Weighed**: whether builders are told that reading a fault in the code is not seeing it happen, or are let off the early run there.
  The first count of the run passed over was 16; a 17th report (498 T29) was found here.
- **Rejected**: letting a fault read in the code go. `why.md` has the case that weighs against it (498 T19), 1 of the 88 reports
  with words on an early run. Those 88 take in faults seen in a log or a run too, so how often the run tells something of a fault
  only read in the code is not known. No task or commit found names a fix among the 17 that failed to mend its fault, but none was
  looked for by running one, and the run saved is about 3 a day.
- **Rejected**: a check of the report's `RED-FIRST` words at the hand-in: the report is written after it, and every builder would pay.
- **Taken**: `unseen_fault_shown_first` as it stood, said outright where builders read it, `scripts/container/builder/common.md` and
  `fix.md`, which had left it to be inferred. No step is added: about 60 bytes over the two files, no command.
- **Reopens**: 1 in 100 of the reports with a `RED-FIRST` field, over the last 1,000, still passing the run over (a GUESS; 1.5 in 100
  before the words), or 100 early runs of faults only read in the code with none that passed on the old code (a GUESS).
