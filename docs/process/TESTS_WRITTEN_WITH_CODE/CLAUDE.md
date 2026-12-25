A builder writes its tests with the code and runs both together; only a bug not yet seen happen is tested first

- `run_with_the_code`: the new tests are not run before the code they test is written. The tests are still owed, and so is the 100% line
  coverage (`COVERAGE_FLOOR_FULL`). A task line that asks "Red-first" is read by this rule. It holds for a check written for a defect
  on a map too.
- `unseen_fault_shown_first`: the one case kept. Where the builder of a bug fix has not seen the fault happen, in a log, a transcript or
  a run, the test that reproduces it is run on the old code first and shown to fail there. Reading the fault in the code is none of
  these. The report's `RED-FIRST` field says what was shown, or `none`.
- `old_run_sends_no_signal`: in that kept case, a test that sends signals is run on the old code only against children it started
  itself, never a computed pid, one out of range, 0 or 1. Instead: test the old code's choice of target as a pure function, or send
  signal 0, which reaches no process.
- `says_what_it_catches`: a test states what it would catch.
- `no_logic_covered_only`: code with no logic (an accessor, a plain data type, a plain copy from one form to another) owes no test of
  its own behavior, only its coverage.

**Asked, not refused**: a builder reads these in its rules and its brief. No check sees the order of the runs, so there is no escape.
