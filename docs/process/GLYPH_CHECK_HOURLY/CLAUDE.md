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
  With a live feature or without, the push asks every owed unit but a hamlet's while the port switch reads `rust-only`, recorded for
  later, whatever the hour; its refusal for an unanswered glyph unit makes them all due until a clean push. A unit is answered by
  its reviewer's verdict record, PASS or NEEDS-WORK, at the pushed tree's engine key or on a sheet unchanged since that verdict but
  for an edit a clean change-scoped round judged (`make review-fixed`), or by the round arbiter's accept of the sheet as it stands
  (`REVIEW_OWED_ON_OCCASION.ships_on_verdict`). Instead:
  dispatch the units, now due, and push again once each is answered. For a case genuinely exempt, such as a drawing change another
  task declared: `REVIEW_GATE_OK="<reason>"` on the push, `REVIEW_OWED_ON_OCCASION.escape_skips_refusal`'s.
- `other_checks_unheld`: no other review check waits for the hour.
- `checkpoint_holds_tick`: at the feature's hourly checkpoint, due after 3,600 s of work on the feature (the GM's figure), `make tick`
  holds until each review unit owed then is dispatched, answered or no longer owed, and the hour's step-back is ruled. Instead:
  dispatch each owed unit, run `make step-back`, and tick once the round arbiter's ruling is recorded. No escape. Suspended while `docs/settings/step-back.json`
  reads `off`: the units then come due as the rules above say.

**Before it is due**:

- `waiting_named`: `make verify T=<task>` names each waiting glyph unit and when it comes due, and writes no dispatch prompt for it.
- `early_refused`: the pair guard refuses the unit's dispatch, naming when it comes due. It judges by the session's own tree, never the
  shell's directory. Instead: wait, and send it with the others.
  A check that must run now: `GLYPH_DUE_OK="<why>"` in the dispatch prompt, two words and eight characters or more, logged; with a
  shorter reason the dispatch stays refused.
