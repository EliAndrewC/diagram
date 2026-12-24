One feature took its first measurement and never its second, and landed 51% slower. Nobody saw it for a day.

- **`both_bookends`: without a measurement from before, "did this get slower" has no answer**, and the next session inherits the
  question. The report of the day told its reader to diagnose a slowdown before shipping, and then passed.
- **`both_bookends` let the first measurement be taken late**, because the commit before the change still holds the same
  code: measured there, it is the same measurement.
- **`both_bookends` stopped at the full run**: `make done` without `FULL=1` never asked for the pair, while a full run asked it of every
  feature, for speed or not. No source says why the line was drawn there.
- **`both_bookends` was retired with what it read.** The pair were timings and call counts of the Python engine, taken by a tool
  that was deleted with it. The engine's cost is held by counted work now.
