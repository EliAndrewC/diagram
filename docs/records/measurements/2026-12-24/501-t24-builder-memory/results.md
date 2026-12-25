# 501 T24: what one builder's tree holds in memory

Read 2026-12-25 01:10Z by `read.py` over the memory sampler's samples (`tree_pss`, 501 T12: the PSS of the processes working in a held
tree, every 10 s or so); its output is `out.txt`. `make task-time-turns-and-tokens SINCE=2026-12-22` gives the same shape over the 588
landed tasks a sample names: peak p10 0.23, median 0.43, p90 1.43, p99 3.14 GiB; mean 0.09, 0.13, 0.26, 0.38.

| window (UTC) | tasks | peak p10 | median | p90 | p99 | highest | tasks past 2 | past 2.5 | past 3 |
|---|---|---|---|---|---|---|---|---|---|
| all three days, 12-22 00:45 to 12-25 01:10 | 668 | 0.22 | 0.43 | 1.43 | 3.24 | 4.6 | 38 | 16 | 8 |
| the last 38 hours, from 12-23 11:00 | 509 | 0.22 | 0.42 | 1.07 | 1.82 | 2.53 | 2 | 1 | 0 |
| at 8 compiler places, from 12-24 15:49 | 129 | 0.26 | 0.44 | 0.91 | 1.61 | 1.74 | 0 | 0 | 0 |

- Of the 8 tasks past 3 GiB, 7 were wide compiles, 5 to 12 compilers at once in the container, back under 3 within 6 samples. The
  eighth, 503 T37, was one script, `python3 /tmp/503-t37-gm.py`, at 3.37 GiB by itself: what a warning is for.
- 3 GiB would have warned 15 times in the three days, and not once in the last 38 hours.
- A process working outside its tree (a script started in `/tmp`) is in no tree's sum, and a peak between two samples is missed.
