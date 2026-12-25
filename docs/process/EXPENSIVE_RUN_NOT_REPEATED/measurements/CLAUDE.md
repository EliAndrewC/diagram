- The guard log's `measure` rows, by rule and by day: the live ones are `~/.claude/guard-log/*.json`, the older ones
  `~/.claude/guard-log/archive/<date>.tar.gz`, about 30 days kept, read whole by `tar -xzO` and `jq`.
- `git log origin/develop`'s subjects opening with a task's id: the tasks landed over the same days. A row names no task, so a
  share taken from the two is a bound from above.
- An `escaped` row is written whether or not a rule would have held the call, so escapes are counted high.
- A gate the lane or `make land` starts writes no row; its run record is `<git common dir>/l7r-records/run-log/`.
- The `last-run` rows, by `make guard-log GUARD=last-run`: `answered-from-last-run` is one call, whichever checks it held. An answer that
  was wrong for its code leaves no mark there.
- The lane's log, `<git common dir>/l7r-lane/lane.jsonl`: an `owed` line with a `repeat` is a batch stopped so.
