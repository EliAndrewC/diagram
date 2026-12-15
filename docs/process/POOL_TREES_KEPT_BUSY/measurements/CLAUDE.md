- `make guard-log GUARD=pool-idle SINCE=<date>` - the guard's firings, by event and case: `blocked/tree-idle` a Stop held over a
  free tree, `blocked/POOL_IDLE_OK-undecided` the escape held over a pick, `escaped/POOL_IDLE_OK` its pass, and each recorded pass
  (`handout-refused`, `base-refused`, the take's refusal, `brief-running`, `pool-paused`, `queue-unread`, `run-done`).
- `git log main` - the landed tasks, by their tick commits, for the window of the last 50.
