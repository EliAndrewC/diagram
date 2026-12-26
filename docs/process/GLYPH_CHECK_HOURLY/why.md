A glyph check costs the most of the review checks and is acted on the least: from 2026-09-26 to 2026-10-12 it took 9.29 hours;
120 of its passes reported a finding and 46 of those were acted on, 5.0 an hour against 12 to 97 for the others. Of its 158 passes 124
were a PASS and 46 a second round or later (history.md's first entry). On the hour, an element changed several times is checked
once, on what it is by then, and the findings are fixed together.

- `due_on_hour`: `GLYPH_HOUR_S`, 3,600 s, is the hour the GM named when he asked for a periodic check; it was not sized from a
  measurement. It is time by the clock: a wait for the GM or an idle stretch counts, and no source says why. A feature done inside its
  first hour has its glyphs checked once, at the landing.
- `hour_from_reopening`: the later of the two is taken because a reopening older than the first event would start the hour before any
  of the work here was done.
  - Closed means a closing status line, every box ticked, or every box but the GM's review ticked with nothing else owed. Ticks count
    because most features close by them and never change the line (history.md's entry on no live feature). The GM's box may stand open
    because a feature lands with his review still to come (`GM_REVIEW_AFTER_LANDING`). A work task as the one open box leaves the
    feature live; no source gives a reason for that.
  - The reopening is looked for `REOPEN_WALK` commits back, 200, a GUESS beside the 137 and 476 commits two features' directories
    held over their whole histories. One further back is not found, and the first event stands: that reopening is more than an hour old, so its
    hour is up either way.
- `batch_together`: units go out one to an agent, so without a batch the first dispatch would begin a new hour and leave the rest of
  its own round waiting. A unit owed again by a fix is held to the next hour because checking after each fix is the cost this decision
  cuts. A dispatch of a unit still due in its batch, or due by the landing, opens no new batch.
- `landing_due`: the pointer to the current feature is not cleared when that feature closes, so a closed feature counts as none, and
  its glyphs are checked once, at the landing, where every glyph unit is owed an answer.
  - Every tree shares the directory the marks are in, so each feature has its own, named by the pointer whether the feature is closed or
    not: most are closed by their push, and a closed feature counted as none would share one mark with the rest.
  - Work with no feature named has nothing to tell one tree's landing from another's, so it shares one mark. Another tree's clean push
    can end it early; a push refused again marks it again.
- `other_checks_unheld`: the yield above was the glyph check's alone; the others are due as soon as they are owed.
- `waiting_named`: so a session knows what is waiting. It is said when `make verify` is run, and nowhere at a turn's end.
- `early_refused`: without a refusal a session slips back into checking after each wave. The rule reads a `glyph-check` dispatch that
  names its unit; one naming none has no hour to ask, and is left to the other rules on a review's dispatch. The refusal
  reaches only a unit owed and not yet due. A dispatch naming a unit that is not owed passes this rule, opens no batch, and is left to
  those other rules too; why it is not refused here is unexplained, no source giving a reason.
  - The escape is for a check that cannot wait for the hour: a landing about to be pushed, not yet refused, whose glyph units are all
    going out now, or a check the GM asks for at once. It opens a batch, so the units beside it become due as well.
    The floor of two words and eight characters is `GUARD_ESCAPE_STATES_REASON`'s for every guard's escape, a ruling, not measured.
  - Where the review tool is not built the hour is not asked and the dispatch passes, since a hook compiles nothing and waits for no
    build.
  - A fault of the code: where the session has no tree of its own, the guard asks the hour of the work tree its shell stands in, so
    an early dispatch can pass or a due one be refused.
