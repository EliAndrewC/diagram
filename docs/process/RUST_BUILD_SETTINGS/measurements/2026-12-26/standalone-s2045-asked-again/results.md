# Does taking a library's file away ask the compiler cache for it again? (S2045)

2026-12-26, `ask-again-trial.sh` on the pinned sccache 0.23.0 and this repository's cargo: two crates, `up` built on `low`, in a cache of their own.
**Answer**: yes. A library that stands is served, one that is gone is compiled and stored, and so is each crate built on it.

| build | hits | misses |
|---|---|---|
| the first | 0 | 2 |
| nothing moved | 0 | 0 |
| `low`'s file away, the cache whole | 2 | 0 |
| `low`'s file away, the cache emptied | 0 | 2 |

**The live cache** at 21:35Z (`stat` of its files): 7,856 entries, 11 GB of its 20, the oldest last read at 19:59 on 2026-12-25. So nothing of the fill, which
began at 17Z on 2026-12-26, had been dropped yet, and promotion's line, 108 of 108, was still true.
