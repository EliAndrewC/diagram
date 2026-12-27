# F530.T12: how often the watchdog would have told of a slow climb

The question: by which rule does the watchdog say that promotion's or validation's usual time has grown, so that it says the climbs there were and
wakes nobody for more?

**Answer: the median and the minutes a change carried, both 1.5 times those of a week before.** Over the lane's log it speaks 4 times, each of
validation as it slowed, and never of promotion. The median alone also speaks twice of promotion, on 2026-12-20 and 2026-12-25, when each run carried
more changes and the minutes a change had fallen.

Measured 2026-12-27, read-only, over `l7r-lane/lane.jsonl` from 2026-11-28T02:06Z to 2026-12-27T15:40Z: 3,820 green first runs of promotion and 328 of
validation, which was switched off on 2026-12-22. `replay.py` beside this file asks each rule every hour; `output.txt` is what it printed. The rule as
built in Rust, run over the same log, told of the same four climbs.

| rule | said of promotion | said of validation | first said |
|---|---|---|---|
| as built: 1.5 times, both figures | 0 | 4 | 2026-12-09T12 |
| the median alone | 2 | 6 | 2026-12-08T15 |
| 1.25 times | 0 | 7 | 2026-12-09T10 |
| 2 times | 0 | 3 | 2026-12-09T20 |
| held to the 7 days just before | 0 | 4 | 2026-12-06T23 |
| held to the one day a week before | 0 | 6 | 2026-12-06T22 |

## By the week

`replay.py`'s reading, seven days from each date (the last one's figures are of less than a day).

| stage | from | green runs | median minutes | minutes a change | changes a run |
|---|---|---|---|---|---|
| promotion | 2026-11-29 | 1191 | 0.8 | 1.2 | 1.9 |
| promotion | 2026-12-06 | 1084 | 0.7 | 1.11 | 2.4 |
| promotion | 2026-12-13 | 783 | 0.9 | 1.2 | 3.7 |
| promotion | 2026-12-20 | 731 | 3.0 | 0.73 | 8.7 |
| promotion | 2026-12-27 | 35 | 0.1 | 0.23 | 8.3 |
| validation | 2026-11-29 | 96 | 4.0 | 1.74 | 4.3 |
| validation | 2026-12-06 | 99 | 16.9 | 3.07 | 6.6 |
| validation | 2026-12-13 | 95 | 25.1 | 5.25 | 6.4 |
| validation | 2026-12-20 | 8 | 46.0 | 2.23 | 23.1 |

Its limits: the log's first 10.5 days have no week before them in full, which is why the last two rows of the first table, needing 8 days, speak sooner on 2026-12-06; and
the one set of figures both chose the shares and tried them.
