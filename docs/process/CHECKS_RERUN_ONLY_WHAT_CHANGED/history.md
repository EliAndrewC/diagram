## Tests chosen by what changed (2026-08-26)

- **Weighed**: the whole suite each time, against the tests that reach the changed code, found by a tool.
- **Taken**: `selected_by_change`. The GM asked for it: `specs/503-top-level-tidy/rulings-2026-08-26.md`. The tool then taken from the
  shelf went with the Python engine; the Rust checks read each crate's inputs instead.
- **Reopens**: a red on main that the choice of checks had passed over, in more than 1 of the last 50 landed batches (a GUESS).

## A lint fix after green tests (2026-12-01, 468 T19)

- **Weighed**: every check again after any fix, against keeping what a lint fix can hardly break.
- **Taken**: `lint_fix_keeps_tests`, `own_attempt_only` and `no_green_kept`. The GM ruled it:
  `specs/503-top-level-tidy/rulings-2026-12-01.md`, RN-065.
- **Rejected**: the fixed code marked green, which would leave the next gate nothing to catch.
- **Reopens**: one test red on main hidden by a kept result, in the first ten such fix-ups.

## A fix to a test or its coverage (2026-12-01, 468 T23)

- **Weighed**: every crate again, against the crates the fix touches.
- **Taken**: `test_fix_keeps_untouched` and `other_red_keeps_nothing`; 468 T253 added a review's findings.
- **Reopens**: a crate built on a touched one found red at the next gate more than once in ten such fix-ups (a GUESS).

## The second run whole, or partial (2026-12-05, 468 T203)

- **Weighed**: the whole gate after a fix-up, as 461 had it, against what the fix-up reaches.
- **Taken**: `partial_rerun`. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`.
- **Reopens**: the re-runs no shorter than whole ones. Four batches were too few to say (468 T205).

## Three rulings in three places, or a decision (2026-12-23, 503 T43)

- **Weighed**: the rulings on the test tool, the lint fix and the second run kept apart, against one decision.
- **Taken**: one decision (503 request.md, 2026-12-22): each asks what a change could have altered.
- **Reopens**: the guard suites' own choice by change (`HOOK_SUITES_RUN_BY_CHANGE`) found to be the same rule when it is converted.
- **Measurements**: how the second run is set
  - `2026-12-23T17-31-51Z`: it stands at `fixup-partial` since 2026-12-05, and the lane has made 374 fix-ups
