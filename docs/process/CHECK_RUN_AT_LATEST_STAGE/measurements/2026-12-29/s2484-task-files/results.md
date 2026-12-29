# Hand-ins refused because a task's own file had moved since the green (S2484)

Measured 2026-12-29T03:00Z from the replies to `make builder-done` in the pool trees' transcripts, by `replies.py` and `sort.py` of
`docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-12-28/s2473-refused-hand-ins/` with the dates in `sort.py` moved, then
`python3 -I moved.py` here, which prints what each such builder wrote to a task's file between its green and the refusal.

| from (UTC) | to | handed in | refused | a conflict | documents moved | of those, open tasks' files alone |
|---|---|---:|---:|---:|---:|---:|
| 2026-12-28 20:42 | 23:53 (S2473) | 65 | 36 | 6 | 14 | 5 |
| 2026-12-28 23:53 | 12-29 02:54 | 31 | 24 | 7 | 5 | 3 |

What had moved in the eight: a task filed 3, the `rule` field of a standalone task's own file 2 (S2411, S2676), a feature's task's own
section 3 (F532.T10, T22, T69). None of these can turn a check that compiles nothing red.
