A background run that has finished is reported to the session once, so it is never described as still going

- `told_once`: a finished run is said to the session at its next prompt or at a turn's end, whichever comes first, and never
  again. It counts as told only where its line reaches the session: at a turn's end, in this guard's refusal over a live run, or
  as added context where nothing refuses. The line says the run's target, its result, its seconds, how long ago it ended,
  and that it is over. Instead of repeating "still running": read what the run said, then report that.
- `own_tree_run`: the run is the session's own tree's, the tree holding its working directory; another tree's run is never
  said, and a session outside any tree, or in one that has recorded no run, is told nothing. Once is per
  tree: the first session to prompt or end a turn there is told, and no later one.
- `report_only`: the report refuses nothing, a failed run's included; the prompt goes on, and a turn's end is kept going
  once for the session to read the line, then may end.

**Escapes**: none, since nothing is refused.

A run still going at the turn's end is `LIVE_RUN_NOT_ABANDONED`'s; a waiter whose producer is dead is
`WAIT_BOUNDED_BY_PRODUCER`'s.
