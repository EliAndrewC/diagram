An owed glyph check waits for the feature's hour, then every owed one goes out together

A `glyph-check` unit is owed on its occasion (`REVIEW_OWED_ON_OCCASION`). **When it is due**, so may be dispatched:

- `due_on_hour`: once an hour (3,600 s, the GM's figure) has passed since the feature's hour began, every glyph unit then owed is
  due.
- `hour_from_reopening`: the hour begins at the feature's first event in its event log or its most recent reopening, whichever is
  later.
- `batch_together`: the first glyph dispatch passed on the hour, or under the escape below, begins the next hour and opens a batch
  of every glyph unit owed at that moment; each stays due until it is dispatched. A unit owed after that, or owed again by a fix,
  waits for the next hour.
- `landing_due`: with no live feature (none named, the named one closed, or no event log of it) a unit is due at the landing alone.
  With a live feature or without, the push asks every owed unit, whatever the hour; its refusal for an unanswered glyph unit makes
  them all due until a clean push.
- `other_checks_unheld`: no other review check waits for the hour.

**Before it is due**:

- `waiting_named`: `make verify T=<task>` names each waiting glyph unit and when it comes due, and writes no dispatch prompt for it.
- `early_refused`: the pair guard refuses the unit's dispatch, naming when it comes due. Instead: wait, and send it with the others.
  A check that must run now: `GLYPH_DUE_OK="<why>"` in the dispatch prompt, two words and eight characters or more, logged.
