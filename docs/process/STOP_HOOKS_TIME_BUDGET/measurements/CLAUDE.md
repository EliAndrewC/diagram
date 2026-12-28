- `bash docs/process/STOP_HOOKS_TIME_BUDGET/measurements/stop-times.sh` reads the guard log's `stop-timing.tsv` and the file before it: the
  `(all)` rows of each event that keeps one, with the median, the 95th percentile and the share at or past one second; the guards with the
  most seconds in rows at or past one second; and the first and last row of each file.
- The bound: the rows are wall time on a machine that builders load, so a run names its load average. The user-level hooks have no row,
  and a guard of a tool event under one second has none either.
- `bash docs/process/STOP_HOOKS_TIME_BUDGET/measurements/call-instructions.sh [<guard>]`, from a tree's root: the instructions the shipped
  guard, or the one named, spends before and after one ordinary call, in millions. A count and no time, so a loaded machine changes nothing but by the programs it
  runs: `gate-write-hooks` looks at each.
- `bash docs/process/STOP_HOOKS_TIME_BUDGET/measurements/kept-share.sh`: the share of the last two hours' tool calls answered from the kept task
  starts with nothing read again. A guard that read the whole log at each call would show about 0, as a missing file does.
  Every session's calls read by the coordinator's tree, so its file alone is asked: a builder tree's is written by its make steps.
- `make call-cost` runs both, for the looks of S2299.
