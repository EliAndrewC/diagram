# What builders compile of `staging`'s newer text, and what would spare it (S2034)

2026-12-26. **Answer**: from 19:42Z to 21:35Z the 57 tasks that built anything compiled 262 such libraries, 3,467 s of unit time. Putting `staging`'s libraries
into the cache as changes land would cost some four times what it saves. One part was of our own making: a conflict in documents alone sent the tree onto
`staging` before its compile.

## Filling the cache with `staging`'s tip

A replay of every commit of `staging`, each library's text placed by the digests of all it is built on (`sim.py`). The 182 libraries, 2,713 s, whose
whole text stood on `staging` can be judged so; the rest are mixed with a task's own change.

| | seconds |
|---|---|
| libraries of 47 landings that brought a new one, 1,696, by each crate's median time | 13,660 |
| of them, compiled later by promotion itself, 386, and so spared it | 3,206 |
| the net cost | 10,454 |
| saved to builders, a fill at each landing with 4 compiles at once: 137 of 182 | 2,243 |
| the same with 8 at once: 182 of 182 | 2,713 |
| a fill of `staging`'s tip after each promotion, 3,903 s: 37 of 182 | 611 |

Builders ever asked for 260 of the 1,696.

## What brought those trees onto `staging`'s text

- **A conflict in documents alone**, refused by `meets-staging` before the compile, the tree sent onto `staging` by the command it names. Of the day's 91
  refusals 31 named no code (`meets.py`, by the transcripts). The nine from 17:00Z, and the first build after each:

| when | task | served | missed |
|---|---|---|---|
| 18:12 | S152 | 1 | 25 |
| 18:34 | S2002 | 0 | 5 |
| 19:18 | S1188 | 1 | 0 |
| 20:28 | S1229 | 1 | 7 |
| 20:51 | S1251 | 45 | 2 |
| 21:03 | S1266 | 5 | 0 |
| 21:11 | S2037 | 0 | 10 |
| 21:17 | S1296 | 13 | 1 |
| 21:35 | S1419 | no build by then | |

  After 19:42Z 19 of those missed were `staging`'s text, 341 s. A hand-in that stops on such a conflict asks no compile after it (`confirmed.rs`), so the
  refusal spared nothing.
- **A start at `staging`**: S1419, prioritized, 23 libraries, 456 s; S2029, blocking, 33, 479 s; 529 T15, a closing half and then its repair, most of the rest.
- **A hand-in refused or stopped, and code edited after it**: S1181, S1187, S1190, S1193 and S1177, 989 s.

## How

`sim.py` reads what S2033's scripts write (`RUST_BUILD_SETTINGS`, `standalone-s2033-cache-misses`: `ex.py`, `g.py`, `c.py`), and `seq.json`, `g.py`'s digests
kept for each commit. The event logs' unit times are of a loaded machine.
