# Which rule keeps the tool store's builds (501 T19)

**The question.** 499 T01 (`../../2026-12-21/499-t01-tool-repeats/results.md`) found tool builds repeating a key that `tool_store_prune`
had removed under its keep of 12 a program. Is a larger count or an age the better rule, and at what disk?

**The source.** `~/.cache/l7r-tools/store/asks.log` whole, 2026-12-20T12:16:21Z to 12-23T22:47:38Z (3.44 days, 2,090 builds kept), read on
2026-12-23. `keep.py` replays it in order, a build's place set by its last use (built, served or waited for), as the store's own is.

## The figures

32 builds repeated a key kept before: 22 on 12-21, 9 on 12-22, 1 on 12-20. They took 4,073 s, 19.7 minutes a day.

| rule | rebuilds avoided | seconds | minutes a day | GB, the last day's peak | GB, its mean |
|---|---|---|---|---|---|
| the newest 12 (before) | 0 | 0 | 0 | 3.5 | 3.4 |
| the newest 24 | 14 | 369 | 1.8 | 6.1 | 5.8 |
| the newest 48 | 27 | 2,650 | 12.8 | 10.3 | 10.0 |
| the newest 73 | 32 | 4,073 | 19.7 | 14.1 | 13.8 |
| the newest 12, or used in 6 h | 26 | 3,836 | 18.6 | 7.2 | 5.8 |
| **the newest 6, or used in 8 h, at most 64** | **32** | **4,073** | **19.7** | **7.8** | **6.3** |
| the newest 12, or used in 8 h, at most 64 | 32 | 4,073 | 19.7 | 8.6 | 7.1 |
| used in 24 h | 32 | 4,073 | 19.7 | 17.5 | 15.9 |

Every rule replayed is in `keep.out`.

- **The age.** The oldest of the 32 had last been used 6.9 hours before, and the furthest back in its program's order had 61 others used
  since. Eight hours is the first whole hour with one to spare.
- **The floor.** Of 3,157 copies served, 2 were of a build unused for 8 hours and past its program's newest 4, none past its newest 6.
- **The ceiling.** 64 a program is the least round count above that 61.
- **The disk.** 27 GB was free on 2026-12-23, against the 15 GB floor a gate run asks. The new rule's peak adds 4.3 GB.

## How it was got

```
python3 -I keep.py asks.log holds.jsonl ~/.cache/l7r-tools/store ../../2026-12-21/499-t01-tool-repeats/secs.out > keep.out
```

## What it does not show

- **The seconds are approximate.** They run from the tree's latest `tool-build` hold to the `built` line. The holds log now starts at
  2026-12-22T13:16Z, so the earlier repeats take 499 T01's seconds where it had them. 11 of the 32 have no hold at all, or none within an
  hour, and count as 0 s. Two rows (1,312 s and 608 s, both research trees) are nearly half the total and may hold time spent waiting.
- **The three values are fitted to these 32.** The same days set them and judge them.
- **The disk figures** take each program at its largest build now in the store. All 14 programs at 64 would be about 19 GB.
