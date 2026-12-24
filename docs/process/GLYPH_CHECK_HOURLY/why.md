A glyph check costs the most of the review checks and is acted on the least: from 2026-09-26 to 2026-10-12 it took 9.29 hours, and
46 of its 120 findings were acted on, 5.0 an hour against 12 to 97 for the others. Of its 158 passes 124 were a PASS and 46 a second
round or later, because it ran after each wave of a long feature and again after each fix. On the hour, an element changed several
times is checked once, on what it is by then, and the findings are fixed together.

- `due_on_hour`: `GLYPH_HOUR_S`, 3,600 s, is the hour the GM named when he asked for a periodic check; it was not sized from a
  measurement. It is time by the clock: a wait for the GM or an idle stretch counts, and no source says why. A feature done inside its
  first hour has its glyphs checked once, at the landing.
- `hour_from_reopening`: counted from the first event alone, a reopened feature's first glyph check would be due at once. The later of
  the two is taken because a reopening older than the first event would start the hour before any of the work here was done.
  - Closed means a closing status line or every box ticked, since most features close by their ticks and never change the line.
  - The reopening is looked for `REOPEN_WALK` commits back, 200, a GUESS far above the 57 commits of the busiest hour a feature's
    directory has had. One further back is not found, and the first event stands: that reopening is more than an hour old, so its
    hour is up either way.
- `batch_together`: units go out one to an agent, so without a batch the first dispatch would begin a new hour and leave the rest of
  its own round waiting. A unit owed again by a fix is held to the next hour because checking after each fix is the cost this decision
  cuts. A dispatch of a unit still due in its batch, or due by the landing, opens no new batch.
- `landing_due`: the pointer to the current feature is not cleared when that feature closes, so a small change made later would be due
  at once on an event log days old; it is checked once, at the landing, instead. A landing owes every glyph unit an answer whatever
  the hour, and the refusal marks the work as landing so that the dispatch it asks for is not itself refused as early.
  - A fault of the code: the mark is one file for all the trees, naming one feature. Another feature's refused push overwrites it and
    any clean push removes it, so a unit can go back to waiting before its own push is clean. A push refused again marks it again.
- `other_checks_unheld`: the yield above was the glyph check's alone; the others are due as soon as they are owed.
- `waiting_named`: so a session knows what is waiting. It is said when `make verify` is run, and nowhere at a turn's end.
- `early_refused`: without a refusal a session slips back into checking after each wave. The rule reads a `glyph-check` dispatch that
  names its unit; one naming none has no hour to ask, and is left to the other rules on a review's dispatch.
  - The escape is for a check that cannot wait for the hour: a landing about to be pushed, not yet refused, whose glyph units are all
    going out now, or a check the GM asks for at once. It opens a batch, so the units beside it become due as well.
  - Where the review tool is not built the hour is not asked and the dispatch passes, since a hook compiles nothing and waits for no
    build.
