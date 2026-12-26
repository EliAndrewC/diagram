# What share of a core does a niceness of 10 or 15 leave a builder? (S1329, 2026-12-26)

**15 gives promotion 9.3 times a builder's share, 10 gives 3.0 to 3.1, and the autogroup's niceness changes nothing.** This repeats 501
T40's measurement of 2026-12-24 before its two proposals were built, and every figure came out the same.

Two processes spin on one core for 6 seconds, each its own session, twice for each row (09:17Z, load average 53 on 22 cores):

| the second process | the first's CPU time to the second's |
|---|---|
| the same | 1.0, 1.0 |
| autogroup at 10 | 1.0, 1.0 |
| process at 10 (the first stands at 5) | 3.0, 3.1 |
| both at 10 | 3.0, 3.0 |
| process at 15 | 9.3, 9.3 |

To run it again: `python3 docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-24/501-t40-builder-nice/share.py 3`. The row at 19 was
cut off by a time limit and is not given. What 15 does to real builds is not measured here: S1954 does that.
