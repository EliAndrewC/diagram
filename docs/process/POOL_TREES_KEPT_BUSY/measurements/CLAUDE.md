- `make guard-log GUARD=pool-idle SINCE=<date>` - the guard's firings, by event and case: today the recorded passes `pool-paused` and
  `soft-cap-lifted`. Of a date before 2026-12-17 alone, when the Stop's demand over a free tree ended: `blocked/tree-idle` a Stop held
  over a free tree, `blocked/POOL_IDLE_OK-undecided` the escape held over a pick, `escaped/POOL_IDLE_OK` its pass, and the passes
  `handout-refused`, `base-refused`, the take's refusal, `brief-running`, `queue-unread` and `run-done`.
- `git log main` - the landed tasks, by their tick commits, for the window of the last 50.
- `2026-12-03/468-t115-hook-cost-after/` - the coordinating session's hook output a turn, before and after 468 T107.
- `2026-12-04/468-t134-pool-idle-after-t130/` - the session's Stops held once a pick stood over a freed tree.
- `2026-12-10/477-t339-pool-idle-miss/` - where a fresh ranking's time went, and how often a finer key would have saved it.
- `2026-12-28/s2641-empty-places/` - builders at work and how long a freed place stood empty, `places.py <from> <to>`, before S2641.
