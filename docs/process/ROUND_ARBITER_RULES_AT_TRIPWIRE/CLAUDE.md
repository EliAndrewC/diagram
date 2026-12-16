Past a check's round cap or at a tripwire, the round arbiter's one ruling binds before the next check or gate

**Run by** the check hooks (`rust/guard/shared/src/checks/`), the review guards, the event-log hook, `make done`, `make land`,
`make tick` and `l7r-gate arbiter` (`rust/gate/crates/arbiter/`).

**Tripwires**: each writes a trigger and refuses what it holds, naming `make arbiter-bundle`, until its ruling is recorded.

- `round_capped`: a check's round on one unit past its cap holds that unit's dispatch (`round:<unit>@<n>`): a record
  check's `ROUND_CAP` (2), a review check's 2, a plan review's `PLAN_ROUND_CAP` (2) a task, a spec review's
  `SPEC_ROUND_CAP` (5), a work-budget stage's `ROUND_CAP` (2). A `continue` lifts the cap one round.
- `quote_fix_held`: a quote-check footnote flagged in `HOLD_AT` (2) rounds, changed between them, holds its page's next
  quote-check dispatch on the page's round trigger.
- `reversal_tripped`: an Edit putting back text an earlier Edit of the file replaced, or a block a page or pop-up dropped
  coming back (`SIMILAR`, 0.6 of its words), holds the check dispatches of the session or builder that made it.
- `red_gate_held`: a second red `make done` in a row holds the next `make done`, and `make land` on an engine landing.
- `cascade_tripped`: past `CASCADE_MIN` (10) check dispatches since the last cascade ruling, more than `CASCADE_RATIO` (1)
  a changed line holds every check dispatch.

**The ruling**:

- `ruling_binds`: `make arbiter-bundle TRIGGER=`, the `round-arbiter` agent on its MANIFEST, then `make arbiter-ruled
  TRIGGER= FILE= AS=round-arbiter`: one ruling a trigger, `continue`, `accept` or `process-fault`, never asked again;
  `BATCH=1` puts every owed round trigger to one ruling.
- `asked_first`: any other process stop - a cap, a waiver, a stuck choice of route - is `make arbiter-ask SUBJECT= WHY=`
  before the GM.
- `fix_held`: a ruling's `tooling_fix` holds the feature's `make tick` until `make arbiter-fix-done` or
  `make arbiter-fix-declined`.

**Escape**: `ARBITER_OK="<reason, two words or more>"` on `make done` or `make land` or in the check's prompt, logged, only
where `round-arbiter` is missing from the agent list. `asked_first` and `fix_held` have none.
