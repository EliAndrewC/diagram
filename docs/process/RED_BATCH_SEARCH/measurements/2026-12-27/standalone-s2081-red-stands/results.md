# Why promotion links test programs again at a text it had passed or failed before (S2081)

2026-12-27. **Answer**: half of the 30 had not passed there. They had failed, in promotion's search for the change behind a red, and a red is kept by
nothing. The other half are asked again by a rule, or read a file that had moved. What the search repeats is whole runs, not only links.

## The 30 test programs, 2026-12-26T17:07Z to 23:59Z

`why.py` lays each to the run that asked for it and to what differs between the two commits (`output.txt`):

| why the kept green did not spare it | programs | minutes |
|---|---|---|
| the crate was red at that text: a later part of the same search, or the next search | 15 | 2.9 |
| asked afresh of `develop` (`RED_CHARGED_TO_ITS_CAUSE.asked_afresh`) | 7 | 1.2 |
| a file its tests declare they read had moved | 7 | 1.1 |
| no cause found | 2 | 0.2 |

That is 31 rows: one program counts twice, built with two sets of tests. The two with no cause are `l7r_gate_land` at 20:36Z and `l7r_gate_lane` at
22:15Z (`why.py` prints the second as `source moved`, but what moved is what the search itself had reverted). 10 seconds: not looked into further.

## A red taken as known

The rule tried: a part of the search that differs from a red run in nothing that run's failing crates rest on is red. `back.py` replays it over
the searches since 2026-12-20 whose snapshot was red in named Rust tests: 7 searches, 18 parts run.

| the rule would say | the run said | parts | minutes |
|---|---|---|---|
| red | red | 6 | 19.1 |
| red | green | 0 | 0 |
| nothing, so it is run | green | 9 | 37.6 |
| nothing, so it is run | red | 3 | 14.9 |

So 19.1 of 71.6 minutes. In two of the six (`check-4213`'s part of 20, `check-4217`'s of 13) the run failed in `land_carry` as well, which the red taken would not name.
Six cases are few: none wrong in 6 does not show that none will be.

## A false alarm, for whoever replays this

A first replay had one part answered red that ran green (`check-4217`, the part of 10 changes). It read the commits alone. The part of 20 had been run
with another change's mend picked onto it (`cured` in its `run` line), so `l7r_records` was another text there. `back.py` now counts what is
picked onto one side alone as moved. The code compares the trees as they are run, with everything picked onto them.
