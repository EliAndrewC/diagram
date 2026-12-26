# Why the waits did not fall (497 T34)

Measured 2026-12-20 by a measure-reader agent from the raw `Phase` and `Hold` lines, 2026-12-18T16:48Z to 12-19T18:21Z (25.6 h) and 12-19T18:21Z to 12-20T03:00Z (8.65 h). Waits are summed a line; a slot is matched to its wait by time, ambiguous for 2,229 of 13,838 holds.

**The lane works for the builds that take it, and the queue for the wide places got longer.** The limit is the number of wide places (2 counted, 2 room), not memory, compiler tokens or processors.

| | before | after |
|---|---|---|
| builders' waits, minutes an hour | 130 | 193 |
| waiting for a wide place, all trees, minutes an hour | 94 | 137 |
| short builds and checks that used the lane | 13% | 36% |
| a short build's wait in the lane | 17 s | 5 s |
| a short build's or check's wait for a wide place | 11-27 s | 25-53 s |
| a long build's wait | 44 s | 83 s |
| compile minutes an hour, builders | 113 | 116 |
| memory in use while a build waits, of 10 GiB (mean) | 4.7 | 5.6 |
| compilers running while a build waits, of 8 tokens | 6.1 | 4.2 |

After the lane, memory in use was 6.7 GiB at the 90th percentile and 9.85 at most, with no kill.

Causes, by the builders' minutes waited an hour after the lane, each saving a GUESS:

1. The queue for wide places, 118: a fifth place, 40-60 saved (494 T22). The fourth cut waits 43-44% (93c22c071d).
2. First token inside a held place, 36 (494 T21).
3. Short builds told wide, about 34: 706 that compiled one crate were told not alone and waited 291 min; the logs do not say why they were told so.
4. Tool builds, 25 of their own waiting, and 35% of the wide places' held minutes; fewer than before (33 to 19 an hour) and longer (73 to 190 s). 489 T63 to T66 reached develop inside the window, so this is measured again before anything is built.

Not in the logs: lock waits, why a build is told wide, a ledger of tokens.
