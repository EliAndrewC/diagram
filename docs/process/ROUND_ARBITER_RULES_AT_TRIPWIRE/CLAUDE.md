Past a check's round cap or at a tripwire, the round arbiter's one ruling binds before the next check or gate

**Run by** the check hooks, the review guards, the event-log hook, `make done`, `make land`, `make tick` and `l7r-gate arbiter`.

**Tripwires**: each writes a trigger and refuses what it holds, naming `make arbiter-bundle`, until its ruling is recorded.

- `round_capped`: a check's round on one unit past its kind's cap (2 a unit; a spec review's 5) holds that unit's dispatch
  (`round:<unit>@<n>`). A `continue` lifts the cap one round. A spec changed after its FAITHFUL starts a new count.
- `quote_fix_held`: a quote-check footnote flagged in `HOLD_AT` (2) rounds, changed between them, holds its page's next
  quote-check dispatch on the page's round trigger. One trigger a page and round names every such
  footnote, and its ruling clears them all.
- `reversal_tripped`: an Edit putting back text an earlier Edit of the file replaced, where the file is a page or
  pop-up some check has dispatched rounds on, or a block a page or pop-up dropped coming back (`SIMILAR`, 0.6 of its words),
  holds the check dispatches of the session or builder that made it.
- `red_gate_held`: a second red `make done` in a row in one tree holds the next `make done` of every tree, and `make land` on an
  engine landing.
- `cascade_tripped`: at `CASCADE_MIN` (10) or more record, modal and impl-drift dispatches since the last cascade ruling, more
  than `CASCADE_RATIO` (1) a changed line, those three kinds are held for the active feature, whoever asks. It counts every
  tree's dispatches since the asking tree left `develop`, over that tree's own changed lines.

**The ruling**:

- `ruling_binds`: one ruling a trigger, `continue`, `accept` or `process-fault`, never asked again; the round
  triggers owed at once of one feature and page queue get one, by `BATCH=1` (`TRIGGERS=<one of them>` where the feature is not
  the active one). Another queue's rounds stay out of it, and held.
- `asked_first`: any other process stop - a cap, a waiver, a stuck choice of route - is `make arbiter-ask SUBJECT= WHY=`
  before the GM; no guard enforces it, only the Makefile's route.
- `fix_held`: a ruling's `tooling_fix` holds the feature's `make tick` until the hand-in that carries it (`make builder-done
  ARBITER_FIX="<trigger>"`), `make arbiter-fix-done` or `make arbiter-fix-declined`. While a builder's tree holds the fix's
  open task, or `make prioritize` named it, it holds only the ticks of the ruling's task and the fix's own, and the feature's
  closing.

**Escape**: `ARBITER_OK="<reason, two words or more>"` on `make done` or `make land` or in the check's prompt, logged, only
where `round-arbiter` is missing from the agent list. `asked_first` and `fix_held` have none.
