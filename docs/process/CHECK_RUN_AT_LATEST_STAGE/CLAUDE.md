A check runs at the latest stage that can hold it, and earlier only where what slips past keeps breaking `develop`

The stages: the builder's own checks, the hand-in to `staging`, promotion of `staging` to `develop`, validation of `develop` for `main`.

- `earlier_only_if_develop_breaks`: a check moves to promotion or to the builders only where the faults it finds keep reaching `develop`
  and breaking it for others, not because validation is slow or finds them first. A proposal states how often the fault has broken
  `develop` and what the check costs each run; without that, mend validation instead. Applied by judgment, no escape.
- `correctness_at_promotion`: promotion asks only whether the changed code is correct: the tests of each crate whose own inputs changed (a
  file its tests declare they read is one, a comment is not) and the suites of the hooks whose own sources changed. A red a change caused
  takes that change back out of `staging`: mend it, hand it in again. No escape. Beside it stands one more check, that no builder step was
  added unweighed (`BUILDER_STEP_WEIGHED.asked_at_promotion`).
- `callers_at_promotion`: promotion tests as well each crate that names a public item the change altered or took away, in a crate it builds
  on: a red there takes the change that altered it back out. In doubt before the hand-in: `make rust-test CRATE=<dir> ONLY=<module>`.
- `dependents_at_validation`: any other crate only built on a changed one is neither compiled nor tested before validation, which runs
  every crate but those `HELD_CODE_LEFT_UNCHECKED.held_code_left_out` leaves out.
- `make_lists_in_builder`: where the work changes a make file under `scripts/make/`, `make builder-checks` also refuses a target it adds
  with no row in `scripts/make/CLAUDE.md`, and a gate command a recipe newly runs that stands on neither list of those that ask for make
  and those that need not (`rust/gate/crates/core/make-forms.json`). So too, where it moves a program's `VERBS` or either list, a verb it
  adds to a program of the gate on neither such list (`OPERATIONS`, or `BARE` of `rust/gate/src/tests/operations.rs`) or on both, one it
  takes out and leaves listed, and one the launcher's `gate_program` does not hand to that program. It compiles nothing and reads only the
  moved lines; promotion holds every line. Instead: add the line the refusal names. No escape. A test of any other declared read is met at
  promotion.
- `lint_at_validation`: only validation lints, and the batch's one fix-up mends the red. A builder sent to repair a lint red lints, with
  `BUILDER_LINT=1`.
- `comments_compile_nothing`: where a builder's whole change is comments, documents or records, `make builder-checks` runs only the format
  and the checks that compile nothing. So too in a light tree for a deletion its hand-in takes
  (`LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back`). A setting under `.settings/`, and anything that cannot be read, counts as code. A change
  misread as comments: `make rust-test CRATE=<dir>` runs the tests.
- `green_confirmed_at_hand_in`: a hand-in runs no test, compile or lint. It is refused, nothing done, unless `make builder-checks` stands
  green for exactly this tree, an open task's own file and a task filed since aside, and for the code of each crate the work changes. A batch's or a lane's repair is asked for its crates' green
  alone, a tree too old to keep greens for none. One that goes on after a stop is asked for the code edited since, and refused while the
  tree's last check is red over exactly what it holds. Instead: run the command the refusal names, hand in again. No escape.
- `documents_moved_keep_green`: where only documents under `specs/` or `docs/` changed while `make builder-checks` ran, the crates keep
  their green, and it asks the checks that compile nothing again by itself, three more times at most. Code or a setting that
  changed leaves no green.

Coverage's place is `COVERAGE_FLOOR_FULL.landing_tier_only`; what a new builder step must answer is `BUILDER_STEP_WEIGHED`.
