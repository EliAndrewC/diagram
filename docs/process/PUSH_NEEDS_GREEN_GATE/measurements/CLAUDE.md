- `make guard-log GUARD=sync-with-main SINCE=<date> FULL=1`, its `gate-stamp-ok` lines - each use of `GATE_STAMP_OK`, with its reason.
- The lane's attempt logs, by the commands in a run's `commands.txt` - how many landings the stamp sent to a gate, and which.
- The bounds: the guard log names no task, so the uses over the tasks landed in the same span are an upper bound of the share; the
  `gate-stamp` lines of `tool-usage.jsonl` count a stale stamp read by a skip and a refused push alike, so they are not used.
