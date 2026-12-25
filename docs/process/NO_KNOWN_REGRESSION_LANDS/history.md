## Work that breaks something: landed with a note, or held (2026-08-17)

- **Weighed**: a known break landed with a record of it, against holding the work.
- **Taken**: `regression_blocks`. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-08-17.md`.
- **Reopens**: a break waived in more than 5 of the last 50 landed tasks (a GUESS), the rule then being drawn too tight.

## A menu of exits, or one expected (2026-08-23, 2026-10-10)

- **Weighed**: the three exits as equals, against the fix as the expected one; and the waiver asked of the GM, against the round
  arbiter.
- **Taken**: `three_exits`, the waiver the arbiter's (feature 379). `docs/process/feature-work/part-2.md` dates the first half to the
  GM, 2026-08-23.
- **Reopens**: the arbiter waiving a regression that a later session then mended within the hour.

## A failure already there (2026-10-01)

- **Weighed**: an older failure left alone under another's feature, as the rule then said, against mending it.
- **Taken**: `older_failure_apart`. The GM had the old wording struck: `specs/503-top-level-tidy/rulings-2026-10-01.md`. It had led a
  session to report a bug it had already traced.
- **Reopens**: a new break passed off as an old one, once.

## Ten seeds at a landing, or 48 and a fresh block (2026-10-17, feature 386)

- **Weighed**: the ten-seed cohort of each fix alone, against 48 seeds at a landing; and a fresh block refused on, against its rate printed.
- **Taken**: `cohort_required` and `fresh_rate_printed`, which the GM approved on the figures of `specs/closed/features/386-landing-cohort/request.md`: 114 s for 48 seeds against 48 s for ten
  (2026-10-17).
- **Rejected**: refusing on a fresh seed's failure: a seed never rolled has no baseline to say whether the change caused it.
- **Reopens**: a seed of 1 to 48 that got worse and landed all the same, once.

## No landing cohort while the port switch is at rust-only (2026-11-19, 444 FR-023, 449 T223)

- **Weighed**: at `rust-only`, running the check with every refusal turned into a note, against not running it.
- **Taken**: `off_at_rust_only`. The check took 17.7 s warm (2026-11-19) on every gated push, for notes alone.
- **Reopens**: a seed found to have got worse on main while the switch stood at `rust-only`, in more than 1 of the last 50 landed
  engine tasks (a GUESS).

## A passage of the workflow document, or a decision (2026-12-23, 503 T43)

- **Weighed**: the rule left as a passage no question asked, against a decision with one.
- **Taken**: a decision (503 request.md, 2026-12-22), with `regression_asked` added.
- **Reopens**: a tool that compares a change's maps and rates with those of the code before it.
- **Measurements**: the breaks put to the arbiter
  - `2026-12-23T17-31-51Z`: of the 1,478 rows of the features' arbiter records, 25 speak of a regression

## The landing cohort's gate had no decision (2026-12-25, S1381)

- **Weighed**: which decision owns `scripts/gates/cohort-gate.sh`: this one, `PAID_CI_RUN_CONDITIONS`, `PUSH_NEEDS_GREEN_GATE`, or an ident of
  its own.
- **Taken**: this one, as `cohort_required`, `fresh_rate_printed`, `off_at_rust_only` and `cohort_escape`: the gate refuses a seed that got
  worse, which `regression_blocks` names already.
- **Rejected**: `PAID_CI_RUN_CONDITIONS`, which carried the gate's row until 523 T14: it says when a paid run may start.
- **Rejected**: `PUSH_NEEDS_GREEN_GATE`: it asks for a green run of the tests, and a cohort may land with seeds that failed before.
- **Rejected**: an ident of its own: its first rule would say `regression_blocks` again, for seeds.
- **Reopens**: the port switch thrown to `integrated`, or a roller that writes the cohort's record: nothing has since the Python driver was deleted (444 T39), so at
  `integrated` every push the gate holds would be refused.
