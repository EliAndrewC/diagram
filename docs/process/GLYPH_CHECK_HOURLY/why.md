A glyph check costs the most of the review checks and is acted on the least: from 2026-09-26 to 2026-10-12 it took 9.29 hours, and
46 of its 120 findings were acted on, 5.0 an hour against 12 to 97 for the others. Of its 158 passes 124 were a PASS and 46 a second
round or later. On the hour, an element changed several times is checked once, on what it is by then, and the findings are fixed
together.

- `due_on_hour`: `GLYPH_HOUR_S`, 3,600 s, is the hour the GM named when he asked for a periodic check; it was not sized from a
  measurement. It is time by the clock: a wait for the GM or an idle stretch counts, and no source says why. A feature done inside its
  first hour has its glyphs checked once, at the landing.
- `hour_from_reopening`: the later of the two is taken because a reopening older than the first event would start the hour before any
  of the work here was done.
  - Closed means a closing status line, every box ticked, or every box but the GM's review ticked with nothing else owed. Ticks count
    because most features close by them and never change the line. The GM's box may stand open because the work has landed by then and
    only his review is left; a work task as the one open box is work in progress, so that feature is live.
  - The reopening is looked for `REOPEN_WALK` commits back, 200, a GUESS beside the 137 and 476 commits two features' directories
    held over their whole histories. One further back is not found, and the first event stands: that reopening is more than an hour old, so its
    hour is up either way.
- `batch_together`: units go out one to an agent, so without a batch the first dispatch would begin a new hour and leave the rest of
  its own round waiting. A unit owed again by a fix is held to the next hour because checking after each fix is the cost this decision
  cuts. A dispatch of a unit still due in its batch, or due by the landing, opens no new batch.
- `landing_due`: the pointer to the current feature is not cleared when that feature closes, so a closed feature counts as none, and
  its glyphs are checked once, at the landing, where every glyph unit is owed an answer.
  - A hamlet's units are set aside at `rust-only` by `PORT_DEFERRED_REVIEWS_RECORDED`, which records them to be owed later: while the
    hamlet's stages are iterated in Rust alone its map is information, and no landing waits on it.
  - A fault of the code: the mark is one file for all the trees, naming one feature. Another feature's refused push overwrites it and
    any clean push removes it, so a unit can go back to waiting before its own push is clean. A push refused again marks it again.
- `other_checks_unheld`: the yield above was the glyph check's alone; the others are due as soon as they are owed.
- `checkpoint_holds_tick`: suspended, not removed, by the GM's ruling of 2026-10-21; the ids are in history.md. It has no escape
  because a session going in circles is the one the step-back is there to catch.
  - Its hour is `GLYPH_HOUR_S` too, 3,600 s: the GM asked for the step-back once a session has spent longer than an hour on a single
    feature, on the glyph check's logic. It was not sized from a measurement.
  - Its hour begins where `hour_from_reopening` says, and begins again at the time `make step-back` opened the last checkpoint, once
    the ruling on it is recorded. Why it restarts from the opening and not from the ruling is unexplained, no source giving a reason.
    A glyph dispatch does not restart it, and its ruling does not restart the glyph check's hour.
  - Unlike the glyph check's hour it leaves out the waits for the GM, since it counts the session's time and not his, and the part
    past 20 minutes of any gap in the feature's event log that no turn's end opened, since idle time is not work on the
    feature. The 20 minutes, `IDLE_S`, is a GUESS.
  - With no live feature, as `landing_due` counts one, there is no checkpoint and `make tick` is not held; why is unexplained, no
    source giving a reason.
  - The hold is there because the step-back is not optional. Why it falls on `make tick` and not on another command is unexplained, no
    source giving a reason.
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
