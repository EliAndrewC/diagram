## A trim no longer passes (2026-12-19, 497 T37)

- **Weighed**: the 100-line bar alone, or a lower one for a function already refused; which refusals a tree knows of; whether the pieces
  of a split are held too; and whether anything passes above the lower bar.
- **Rejected**: the bar alone: 494 T63's `bundle` was refused at 106 lines and its fix, one 15-line step moved out, left it at 91. That bar
  cannot tell a trim from a split. The GM asked for a split in its place (497 `request.md`, 2026-12-19).
- **Taken**: `split_by_steps`, `lower_bar_once_refused` at 70 lines, `pieces_held_too`, `one_step_reason` and `refusal_remembered`, asked
  by the builder's checks and, for the one mending a red batch, as `asked_of_the_mender` says.
- **Reopens**: more than 5% of the last 200 landed tasks adding a `ONE STEP` reason, each reason taken as a task and so a bound, or a split
  a reviewer finds made the code harder to read (each a GUESS).

## Length leaves the builder's own checks (2026-12-23, 516 T21)

- **Weighed**: `make builder-checks` asking a function's length of the delta, as 477 T677 had it do, or leaving it to promotion.
- **Taken**: promotion, whose lint refuses past 100 lines; `asked_of_the_mender` keeps `make lint-fix` and `make crate-checks`, for
  `why.md`'s reason.
- **Rejected**: the builder's checks: the GM had ruled lint out of them (516 T21's plan section).
- **Reopens**: a function's length the red of more than 5% of the last 200 landed tasks' batches (a GUESS).

## An ident of its own (2026-12-25, 528 T28)

- **Weighed**: which decision owns this procedure: `FILE_LINE_CAP`, `PYTHON_FUNCTION_STATEMENT_CAP`, `GUARD_ESCAPE_STATES_REASON`, or an
  ident of its own.
- **Rejected**: `FILE_LINE_CAP`, whose `split_never_trimmed` is the nearest: its reason is another (a trimmed file meets its bar again at
  the next edit), nothing there is remembered or held lower, and either figure can change without the other being weighed.
- **Rejected**: `PYTHON_FUNCTION_STATEMENT_CAP`: retired with the Python, it never held what a refused function must come back as.
- **Rejected**: `GUARD_ESCAPE_STATES_REASON`: it sets how long the reason of `one_step_reason` must be, not what the reason opens.
- **Taken**: this ident, each rule as the code has it; no behavior changed. The 100-line cap itself is not a rule here: its owner is
  524 T34's to settle.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-44-42Z/` - of 9 refused functions the pool trees remember, 5 stand at 60 lines or fewer, 3 are
    gone, and 1, split from 100 lines to 67, has grown to 77 since; no function takes the `ONE STEP` reason.
- **Reopens**: 524 T34 finding that the cap and this procedure must be weighed as one.

## The 100-line cap is a rule of this decision (2026-12-25, S1391, filed as 524 T34)

- **Weighed**: which decision owns the cap on a Rust function's length, by `docs/process/placement-checklist.md`: this one, `FILE_LINE_CAP`,
  `PYTHON_FUNCTION_STATEMENT_CAP`, `RUST_BUILD_SETTINGS`, or an ident of its own.
- **Taken**: this one, as `hundred_line_cap`, on the question whether the two are weighed together: `lower_bar_once_refused` is set below
  the cap and is asked only of what the cap refused, so moving the cap means weighing the 70 again. No behavior changed: the cap is the
  GM's 100 (370's `request.md`), held on Rust since 444 T17. Answers RN-011 with `hundred_line_cap`.
- **Rejected**: `FILE_LINE_CAP`: its rule and its reason are of a file, and either figure moves without the other.
- **Rejected**: `PYTHON_FUNCTION_STATEMENT_CAP`: it holds the same ruling, but on Python's statements, and is retired; it now names this
  ident as its replacement.
- **Rejected**: `RUST_BUILD_SETTINGS`: its `few_lints_allowed` says which lints are switched off, not where a lint's threshold stands.
- **Rejected**: an ident of its own: the checklist gives one only where no standing decision fits.
- **Reopens**: the GM reconsiders the number, or a survey of the lines, not the statements, that projects allow a function finds 100 rare.
