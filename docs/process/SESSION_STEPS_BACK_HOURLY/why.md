A session deep in one feature does not see its own loops, its packing against a number nobody researched, or a guard that wastes its
time. A look at its hour from outside had found such faults by hand, so the look was made automatic.

- `hour_of_work`: the hour is the glyph check's constant, `GLYPH_HOUR_S`, 3,600 s: the GM asked for the step-back once a session has
  spent longer than an hour on one feature, on that check's logic. It was not sized from a measurement.
  - The start is the feature's first event or its latest reopening, whichever is later, as `GLYPH_CHECK_HOURLY.hour_from_reopening`
    has it. A glyph dispatch does not restart this hour, and a ruling here does not restart the glyph check's.
  - Waits for the GM are his time, not the session's, and idle time is not work on the feature. A gap opened by a turn's end that no
    prompt of the GM's closes is left in; why is unexplained, no source giving a reason. The 20 minutes, `IDLE_S`, is a GUESS.
  - Why a feature that is closed or has no event log has no checkpoint is unexplained, no source giving a reason.
- `opened_past_hour`: a session that ticks nothing for hours would never meet a hold on the tick alone. The dispatches of one message
  were decided together, before the refusal could be read, so refusing some of them only splits the message; 5 s,
  `SAME_MESSAGE_S`, is a GUESS at how long one message's dispatches take to arrive. A gate is a decision of its own.
  - Two dispatches sent by different sessions of one tree within the 5 s read as one message.
- `tick_held`: the step-back is not optional, and the session going in circles, the one likeliest to want an escape, is the one it is
  there to catch. Why the units hold `make tick` and not another command is unexplained, no source giving a reason.
  - A unit is answered by a verdict of PASS or NEEDS-WORK at the tree's engine key, or at an older key while its own sheet hashes as
    the review read it: the key covers every sheet, so another sheet's edit would otherwise put the unit back.
- `ruling_restarts_hour`: why the hour counts from the opening and not from the ruling is unexplained, no source giving a reason.
- `switch_suspends`: the GM suspended the step-back and did not remove it, so its code, its bundle and its commands all stand. The round
  arbiter's rulings at its tripwires are another decision's and go on.
  - A missing switch file reads as on, so that a lost file does not end the step-back unseen. The refusal then names the missing file
    first, and a tree whose own build says the step-back is suspended is believed, since its layout may have moved the file.
