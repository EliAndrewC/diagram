- The guard log's entries of guard `builder-pool`, counted by event and rule: `make guard-log GUARD=builder-pool` lists the
  live ones, about a day's; the older days are `~/.claude/guard-log/archive/<date>.tar.gz`, read whole by `tar -xzO` and `jq`.
- `git log main`'s landed-task subjects - the window of the last 50 landed tasks.
- `<git common dir>/builder-pool.log`, its `make`, `adopt` and `drop` lines by `jq`: a pool tree gone with no `drop` line was
  removed by hand.
