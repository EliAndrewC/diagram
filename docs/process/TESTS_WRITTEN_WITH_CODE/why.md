A run of the new tests before the code costs a compile and a wait for a build place, and here it seldom told the builder anything. In 12
hours of 2026-12-19, of 33 tasks that landed code and ran their tests, 5 had a surprise and none changed its design; the early runs took
207 of 4,382 builder minutes, of which an estimated 40 to 136 are saved without them.

- `run_with_the_code`: three of the five surprises were faults of the test's own setup, which the first run after the code shows as
  well. A fourth test passed early, the old code already doing what it asked, and stayed as a pin. The rule is about the compile, so
  trying a new rule of a review agent on a sheet that still has the fault (`docs/process/feature-work.md`) is outside it: that compiles
  nothing.
- `unseen_fault_shown_first`: the failing test is then the only proof that the fault is real. A fault seen in a log, a transcript or a run
  has that proof already. A reading can be wrong: one test of a site read as faulty passed on the old code, so nothing was wrong there
  that a test could see.
  - It is not always kept. Of 1,098 reports with the field, written 2026-12-20 to 2026-12-25, at least 17 name a fault their builder had
    only read in the code and whose test was not run on the old code; 3 of them say the run was owed. So what a builder reads says
    outright that reading the code is not seeing the fault.
- `old_run_sends_no_signal`: the old code may be the very code that lacks the guard. One such test gave it a pid that `kill` read as -1,
  every process, and it ended the whole container, twice. The guard itself is tested on the new code only.
- `says_what_it_catches`: the fifth surprise was a test that tested nothing until it was rewritten, and only the early run showed it.
  Without that run nothing but the test's own words says what it is for. That this was the reason for keeping the rule is not recorded.
- `no_logic_covered_only`: such code was let off the test written first, and stayed let off when that went. No reason is recorded for
  where the line stands.
