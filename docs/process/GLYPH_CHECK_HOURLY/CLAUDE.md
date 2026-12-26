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
  With a live feature or without, a push refused for an unanswered glyph unit makes every owed one due, whatever the hour, until that
  feature's own clean push; work with no feature named shares one landing. Instead: dispatch the units, now due, and push again once each is answered. Which units the push asks, what answers one
  and the escape are `REVIEW_OWED_ON_OCCASION`'s, `ships_on_verdict` and `escape_skips_refusal`.
- `other_checks_unheld`: no other review check waits for the hour.
- The feature's hourly checkpoint, which holds `make tick`, is `SESSION_STEPS_BACK_HOURLY`'s.

**Before it is due**:

- `waiting_named`: `make verify T=<task>` names each waiting glyph unit and when it comes due, and writes no dispatch prompt for it.
- `early_refused`: the pair guard refuses the unit's dispatch, naming when it comes due. It judges by the session's own tree, never the
  shell's directory. Instead: wait, and send it with the others.
  A check that must run now: `GLYPH_DUE_OK="<why>"` in the dispatch prompt, two words and eight characters or more, logged; with a
  shorter reason the dispatch stays refused.
