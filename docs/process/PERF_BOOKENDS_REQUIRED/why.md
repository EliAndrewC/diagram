- **`both_bookends`: without a measurement from before, "did this get slower" has no answer**, and the next session inherits the
  question.
- **`both_bookends` refused only on a missing measurement**: whether the pair exists is certain, whatever it shows.
- **`both_bookends` still required the pair when its result refused nothing**, so that a slowdown could be traced later to when
  it began.
- **`both_bookends` let the first measurement be taken late**, because the commit before the change still holds the same
  code: measured there, it is the same measurement.
- **`both_bookends` stopped at the full run**: `make done` without `FULL=1` never asked for the pair, while a full run asked it of every
  feature, for speed or not. No source says why the line was drawn there.
- **`both_bookends` was retired with what it read.** The pair were timings and call counts of the Python engine, taken by a tool
  that was deleted with it. The engine's cost is held by counted work now.
