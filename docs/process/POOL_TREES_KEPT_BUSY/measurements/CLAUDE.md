- `make guard-log GUARD=pool-idle SINCE=<date>` - the guard's firings, by event and case: today the recorded passes `pool-paused` and
  `soft-cap-lifted`. Of a date before 2026-12-17 alone, when the Stop's demand over a free tree ended: `blocked/tree-idle` a Stop held
  over a free tree, `blocked/POOL_IDLE_OK-undecided` the escape held over a pick, `escaped/POOL_IDLE_OK` its pass, and the passes
  `handout-refused`, `base-refused`, the take's refusal, `brief-running`, `queue-unread` and `run-done`.
- `git log main` - the landed tasks, by their tick commits, for the window of the last 50.
