- `bash docs/process/STOP_HOOKS_TIME_BUDGET/measurements/stop-times.sh` reads the guard log's `stop-timing.tsv` and the file before it: the
  `(all)` rows of each event that keeps one, with the median, the 95th percentile and the share at or past one second; the guards with the
  most seconds in rows at or past one second; and the first and last row of each file.
- The bound: the rows are wall time on a machine that builders load, so a run names its load average. The user-level hooks have no row,
  and a guard of a tool event under one second has none either.
