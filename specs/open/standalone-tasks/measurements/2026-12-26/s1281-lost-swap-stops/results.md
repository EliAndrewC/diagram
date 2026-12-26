# Hand-ins stopped on lost swaps in the two days after 516 T01 (S1281)

Measured 2026-12-26 from the hand-ins' `swap` lines of `l7r-events/`, 2026-12-23T20:26Z (516 T01's landing, 6436d23e56) to 2026-12-25T20:26Z,
by `stops.sh` here (`stops.txt` is its output), and from the 1,124 reports written since, their text searched for a lost swap. A stop is
now 11 swaps of `staging` lost in one run (`HAND_IN_TRIES` is 10).

| what | figure |
|---|---|
| swaps won, lost | 770, 843 |
| hand-ins stopped on the bound | 3 |
| of those, run again by the same session in the same tree, and won | 3 |
| of those, left with no builder | 0 |

| task | stopped | won | between |
|---|---|---|---|
| 526 T52 | 12-24T21:26Z | 21:30Z | 4 min |
| 528 T07 | 12-25T05:56Z | 06:06Z | 10 min |
| 528 T13 | 12-25T06:01Z | 06:08Z | 6 min |

The three builders' reports say the same: each ran the command again itself. One hand-in's last swap was lost and never won, r712 of
2026-12-24T17:21Z: it lost one swap, and its builder was then refused because another task had answered its repair.

The span each carry takes, settle to tick, by `F501/measurements/2026-12-22/501-t75-carry-span/carry.sh` with its `run[k]==4` raised to 11:

| from | to | carry, median | 90th percentile | won | lost | stops |
|---|---|---|---|---|---|---|
| 12-23T20:26Z | 12-25T06:45Z | 51 s | 89 s | 444 | 569 | 3 |
| 12-25T06:45Z | 12-26T07:00Z | 21 s | 44 s | 507 | 310 | 0 |

12-25T06:45Z is the landing of cfd0c348a0, which writes a hand-in's ledger rows once a run. Other changes to the hand-in landed in the
second span too, and how many hand-ins ran at once was not measured, so the table does not say which made the difference.
