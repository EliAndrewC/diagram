- `<git common dir>/builder-pool.log` - the pool's log, one JSON line an event: each `brief` line's `sched_ok`, the ground a
  brief departing from the pick was taken on (`departure_refused`), read with `jq` or a script over its `utc`.
- `make guard-log GUARD=pool-idle SINCE=<date>` - the Stop's firings, of a date before 2026-12-17 alone, when the Stop's demand
  ended: `escaped/SCHED_OK` a Stop line passing a pick over (`pass_kept`), `blocked/SCHED_OK-no-ground` and
  `blocked/SCHED_OK-repair-unnamed` its holds.
- `git log main` - the landed tasks, by their tick commits, for the window of the last 50.
- `2026-12-18/489-t93-fixed-cost/` - what a builder pays for a task whatever its size, and what batching small tasks would save.
- `2026-12-23/511-t22-priority-scripts/` - whether a prioritized task's builds need a compile class of their own.
- `2026-12-28/s2456-order-weighed/` - the queue of 2026-12-25 to 28 replayed in other orders: which parts of an order earn their place, and how
  far a saving said at filing stands from what came. `replay.py` prints the minutes lost to waiting for 100 tasks finished.
