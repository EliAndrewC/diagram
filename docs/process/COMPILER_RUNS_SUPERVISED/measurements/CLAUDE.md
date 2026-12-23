- The event logs (`<git common dir>/l7r-events/`): `ls -l alive/` - the slow runs' records, their count, sizes and times; `jq`
  over the `*.jsonl` Phase lines - `select(.alive)` the records written a day, `select(.step == "under-load")` each load run's
  bound and how it ended (`.ended`, `.cut`, `.red`).
- `git log main --format='%cI %s'`, the ticked task commits - the window of the last 50 landed tasks.
- `2026-11-27/land-test-time/` - 451 T455's measurement of the land crate's slow green runs, which `slow_runs_recorded` was
  built from.
- `2026-11-27/hung-test-runs/` - which test hung in each long test run, and whether it still could.
