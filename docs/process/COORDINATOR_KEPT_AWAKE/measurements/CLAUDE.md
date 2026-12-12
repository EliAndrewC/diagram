- `make guard-log GUARD=pool-idle SINCE=<date> [EVENT=<event>]` - the pool-idle guard's firings read from the event logs, by
  event and case: `lane-unwatched`, `lane-stalled` and `owed-unwoken` holds, `LANE_WAIT_OK` escapes, `pool-paused` passes.
