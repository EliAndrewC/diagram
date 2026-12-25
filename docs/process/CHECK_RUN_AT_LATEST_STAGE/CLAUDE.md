A check runs at the latest stage that can hold it, and earlier only where what slips past keeps breaking `develop`

The stages: the builder's own checks, the hand-in to `staging`, promotion of `staging` to `develop`, validation of `develop` for `main`.

- `earlier_only_if_develop_breaks`: a check moves to promotion or to the builders only where the faults it finds keep reaching `develop`
  and breaking it for others. That validation is slow, or is the first to find a fault, is no reason to move one.
- `correctness_at_promotion`: promotion asks only whether the changed code is correct: the tests of each crate whose own inputs changed,
  whole, and the suites of the hooks whose own sources changed. A file its tests declare they read is a crate's input; a comment is not. The
  project's standards (lint, coverage, the records) are validation's. One exception: `BUILDER_STEP_WEIGHED.asked_at_promotion`.
- `dependents_at_validation`: a crate only built on a changed one is neither compiled nor tested by a builder or at promotion. Validation
  runs every crate, but those `MAP_CHECKS_WAIT_ON_SWITCH.map_crates_left_out` leaves out. A builder who doubts one runs `make rust-test
  CRATE=<dir> ONLY=<module>`.
- `lint_at_validation`: neither a builder nor promotion lints. Validation does, and the batch's one fix-up mends the red. Only a builder
  sent to repair a lint red lints, with `BUILDER_LINT=1`. Where `check-tier-checks` names `lint-changed` again, its red is reported and
  puts no change out.
- `comments_compile_nothing`: where a builder's whole change is comments, documents or records, `make builder-checks` runs the format and
  the checks that compile nothing. A setting under `docs/settings/`, and anything that cannot be read, counts as code.
- `green_confirmed_at_hand_in`: a hand-in runs no test, compile or lint again. It is refused at once, nothing done, unless
  `make builder-checks` stands green for exactly this tree and for the code of each crate the work changes. A batch's or a lane's repair
  is asked for its crates' green alone. Instead: run the command the refusal names, then hand in again. No escape.

Coverage's place is `COVERAGE_FLOOR_FULL.landing_tier_only`; what a new builder step must answer is `BUILDER_STEP_WEIGHED`.
