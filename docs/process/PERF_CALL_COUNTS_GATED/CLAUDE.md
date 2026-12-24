Retired: a feature's call counts refused the push when they rose, and its timings were only printed.

Nothing here is in force. The rules are kept as they stood from 2026-10-26 to 2026-11-07, over the Python map engine, since deleted.
What refuses a push for its counted work now is `docs/process/TIME_THE_GOAL_COUNT_THE_GATE/`, which also holds that time is the goal.

- `calls_refuse_push`: a push was refused while its feature's newest `-end` snapshot made more Python calls than its `-start`, on
  the same seeds and sizes: over 5% more in any stage on a seed, or over 2% more in the total (both GUESSES). A decrease was printed
  and owed nothing. `make done` was to print the same comparison; the push alone refused on it.
- `uncomparable_refused`: a pair that could not be compared - other interpreter or library versions, or a snapshot with no counts -
  was refused too. Instead: take the `-start` again on the current versions, or ask for the accept,
  given when the pair's change was the versions' alone.
  A pair on differing seeds or sizes was not refused for that: it was judged on the stages, seeds and sizes both snapshots held,
  the total too, and passed if they shared none.
- `arbiter_accept_clears`: no escape token. The round arbiter's accept on that pair, asked with the `make arbiter-ask
  SUBJECT=<NNN>-calls-<commit> WHY="..."` the refusal filled in, let the push through; a new `-end` needed a new one.
- `timings_printed`: a timing was printed beside the counts and refused or flagged nothing.
- `records_unowed`: the records of a slowdown's cause and review (`make perf-explain`, `perf-confirm`, `perf-audit`,
  `perf-arbiter`, `perf-signoff`) stayed for an investigation, and no push waited on one. The main session could not write
  the records: their commands prompted, and declined without `AS=perf-audit`.
