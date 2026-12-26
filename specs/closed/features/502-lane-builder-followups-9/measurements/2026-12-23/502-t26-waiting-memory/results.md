# 502 T26: what our own waiting tools hold, after

Measured 2026-12-23. Method: 20 looks about 2 s apart at every process whose program is an `l7r-gate*` or `l7r-rust*`, each one's
`RssAnon` from `/proc/<pid>/status` (`sample.txt`: look, kB, command). The looks ended at 04:00:01 AM ET. The host was loaded (load average about 100), so they
took longer than the 40 s of the sample before. The programs running were not the same as on 2026-12-22, so a process's mean is
compared, not the total.

| program | 2026-12-22, a process | 2026-12-23, a process |
|---|---|---|
| test runs' parents (`l7r-rust test`) | 0.69 GiB over 3: 236 MB | 99 MB over 3.5: 28 MB |
| hand-ins and landings (`l7r-gate-land land`) | 0.74 GiB over 4: 189 MB | 72 MB over 1.1: 65 MB |
| page-session runners | 0.24 GiB over 3: 82 MB | 363 MB over 9: 40 MB |
| the correctness tier's runner, in a check | 217 MB (one read, 202 live) | 223 MB: its fix is this task's second part, not yet running |
| the lane's runner | 430 MB (one read, 372 live) | none ran |

All of them together: about 2.4 GiB on 2026-12-22, 2,096 MB on 2026-12-23. The first part (commit 1c5ad149db) was running in both of the first two rows.

## The runners' live rows

Method: the real `lane.jsonl` (15.6 MB) and `builder-pool.log` (11.1 MB) copied and read by the tail reader in one test process,
`RssAnon` read after each step, `malloc_trim` before each reading (a scratch test, 2026-12-23, not kept).

| state | RssAnon |
|---|---|
| before any reading | 0.8 MB |
| both logs kept parsed, one copy | 185 MB |
| what the batch step held through a batch (the lane's rows, its batches' lines, a copy of the pool's rows), one line appended | 369 MB |
| those dropped | 184 MB |
| the kept rows released and the heap settled | 23 MB |

So the 372 MB live in the lane's runner is two copies of the logs. The second was the batch step's own.

## Not covered

- `record search` did not run during these looks, so its 269 MB of 2026-12-22 has no figure after.
- `record record-owed`, `record check-bundle` and `record apply-edits` were seen at 225 to 245 MB. These looks do not tell whether they
  were working or waiting.
