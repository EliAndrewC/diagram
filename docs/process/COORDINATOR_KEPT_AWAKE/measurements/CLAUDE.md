- `make guard-log GUARD=pool-idle SINCE=<date> [EVENT=<event>]` - the pool-idle guard's firings read from the event logs, by
  event and case: `lane-unwatched`, `lane-stalled` and `owed-unwoken` holds, `LANE_WAIT_OK` escapes, `pool-paused` passes.
- `2026-12-03/468-t129-wake-bytes/` - the session's wakes and the bytes it was shown, before and after informational lines stopped waking it.
- `2026-12-13/477-t486-owed-wakes/` - the lane wait's owed lines replayed under 477 T486's rules.
