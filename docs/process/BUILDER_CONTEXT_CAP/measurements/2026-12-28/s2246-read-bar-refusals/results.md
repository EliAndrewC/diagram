# S2246: what builder-confine still refuses a day, measured 2026-12-28 at about 18:30 UTC

Commands: `make guard-log GUARD=builder-confine SINCE=2026-12-20 FULL=1`, rows of session `unknown` (tests') left out, counted by day
and rule; `make builder-turns SINCE=2026-12-28T17:30Z` and `SINCE=2026-12-28T00:00Z`.

| day | whole-read refused | whole-read escaped | plan-read refused | outside-tree refused |
|---|---:|---:|---:|---:|
| 2026-12-24 | 978 | 712 | 225 | 26 |
| 2026-12-25 | 1,547 | 1,182 | 323 | 36 |
| 2026-12-26 | 1,452 | 879 | 12 | 57 |
| 2026-12-27 | 416 | 207 | 2 | 15 |
| 2026-12-28 (to 18:30) | 729 | 41 | 0 | 46 |

| a builder, at the mean | since 17:30Z, 16 tasks | all of 12-28, 340 tasks |
|---|---:|---:|
| turns with a read refused | 0.69 | 1.64 |
| calls the read bar refused | 0.94 | 2.04 |
| bytes read late, thousands | 135.26 | 105.59 |

The late bar rose to 16,000 bytes at 17:25Z (S2538), so the first column is the bar as it stands and the second is mostly the old one.
16 tasks is a small sample.
