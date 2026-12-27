# Why promotion compiled again at a text it had built before (S2067)

2026-12-26. **Answer**: until S1947 landed at 17:07Z promotion read no shared cache at all, and since then the cache has served nearly all of it.
What it still misses is 1.1 minutes in four hours. The cause of that is known, and its mend costs more than it saves.

## Where the minutes stand

Promotion's minutes under `BACK` in S1749's `again.py`, 2026-12-25T23:01Z to 2026-12-26T23:59Z, split at S1947's landing (`runs.py`):

| what was compiled again | minutes | crates | where it stands |
|---|---|---|---|
| anything, before 17:07Z | 27.1 | 626 | ended by S1947: no run of promotion's tree wrote a `shared-build` line before it |
| libraries, 18:48Z to 19:24Z | 2.6 | 136 | served: the six runs had 140 hits, but their lines could not say so before S2005's program ran |
| libraries, 20:36Z to 22:03Z | 1.1 | 11 | true misses, below |
| test programs, after 17:07Z | 5.2 | 30 | sccache keeps libraries alone, so each is linked again |

S2045 is no part of it: in that time nothing had been dropped, the cache being at 11 of its 20 GB.

## The 11 true misses

- Shown on two runs at the same code (21:36Z and 22:01Z; the commits differ in five task files): 39 of 41 libraries were served, `l7r_gate_checks` and
  `l7r_gate_land_filing` were not.
- In the cache one library stands under several keys with the same `.rmeta`: 481 of 7,461 entries of ours. So something it is built on had other bytes.
- **The cause**: a library compiled over the state the compiler keeps (`-C incremental`) is the same library in other bytes. `l7r_lane`, one text,
  its `.rmeta` over five compiles (`one-library.sh`): from nothing 1 file, over its kept state 3, with incremental off 1. The bytes of a library are
  in the key of all built on it.
- **Not shown**: how the tree and the cache came to hold different bytes of one library. Two trees that compile it at once and both store it would do it.

## The mend that was tried, and not taken

The wrapper took `-C incremental` out where the cache is asked. `kept-state.sh`: `l7r_records` edited and put back three times, and the five crates of
ours that stand on it compiled after it.

| | libraries as at first, of 3 returns | processor time of a rebuild, mean of 6 | seconds, the six |
|---|---|---|---|
| state kept, as today | 1 | 9 s | 5 to 26 |
| state taken out | 3 | 77 s | 35 to 48 |

That is about 11 s more a library. Promotion compiled 1,832 libraries of ours in the 6.9 hours from 17:07Z, so by proportion the mend would cost some 5.7 hours of processor
time in them, to save 11 libraries. A GUESS in part: the trial's edit is one added function, and a wider edit gains less from the kept state.

## How it was got

`again.py` of `docs/process/BUILDER_TREES_FROM_POOL/measurements/2026-12-26/standalone-s1749-same-content/`, then `runs.py` on its output. The trials ran in a scratch clone at
`1642f37159`, the machine at a load of 40 to 60, so read the processor time before the seconds. The two sides ran one after the other, once each.
