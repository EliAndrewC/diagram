# Why a builder's tree misses the shared compiler cache (S2033)

2026-12-26. **Answer**: no entry stored since the fill began had been lost. Of what builders' test builds asked for from 19:42Z to 21:08Z, every library that
stood on `develop` was served, 161 of 161; the 193 missed were of `staging`'s newer commits, which promotion had not reached. The cache was about to
lose libraries all the same: it drops them by their age, however often they are read.

## (a) Were the missed libraries stored before?

- **Lost: none.** The cache held 7,857 entries, 10.74 GB, every hour's from 00Z on (21.1 h) and none of an earlier hour (`f.py`). The filled cache's first entries are
  of 17Z. So nothing it stored had been dropped by 20:33Z.
- **Dropped by age.** No entry's file had a later time than its writing, after some 1,550 libraries served. Tried on the pinned sccache (`last-use-trial.sh`):
  three libraries, the first read again, a fourth stored at a limit of three. The first was the one dropped. With its file given the time of that
  read, it stood. So `develop`'s unchanged libraries would have gone from about 14Z on 2026-12-27, 21 h after the fill.
- **The limit**: 512 MB stored an hour, 766 MB in the busiest (10Z). A day of the busiest is 18.4 GB; 20 GiB is that, or 42 h of the mean. 41 GB were free on `/`.

## (b) What `cargo check` compiles

- Five runs with a check step from 17:07Z to 21:08Z compiled 113 units in 554 s of unit time, 4.9 s each.
- 52 of them, one run's at 19:40Z, stood on `develop` or were outside crates: a fill of check builds would have served those, 305 s. Of the later 37 misses 33 were
  `staging`'s and 4 the next section's `serde`: it would have served none.
- Its cost: at 18 libraries a move (S1947's median) and 9 fills in that time, 162 units, about 790 s, by proportion, in promotion's own run. That is over twice
  what it saves, so it is not filled.

## (c) The other misses

| when (UTC) | what | how many |
|---|---|---|
| 19:42 to 21:08, test builds | on `develop`: served | 161 of 161 |
| the same | `staging`'s newer commits: served, another tree having compiled them first | 736 |
| the same | the same, the first tree to ask | 193 |
| the same, check builds | `serde` and `serde_core`: each compiles in a path of its own tree (`OUT_DIR`), so the rule leaves them the tree's | 4 |
| 17:43 to 19:42, test builds | misses of 76 runs | 280, at least 119 of them of libraries on `develop` |

- **Trees that start at `staging`** (`WORK_COMPARED_WITH_DEVELOP.staging_start`): a prioritized or blocking task, or one that waits on a hand-in. 8 of 13 held trees did, at
  21:12Z. The first one compiles what promotion has not, and the rest are served it.
- **The 119** came as the fill's code spread. Some trees had been handed out before it reached `develop` (S1991's, at 16:57Z). One was not (S1105's, 18:40Z): 19 misses, 16 of
  them libraries promotion had stored at 18:31Z to 18:35Z byte for byte, under another key. Which part of the key differed was not found; after 19:42Z no library on `develop`
  missed.
- **The same bytes under a second key**, all trees (`y.py`): 179 of 927 entries stored from 17:10Z to 19Z, 49 of 1,000 from 19Z to 21:18Z. The later ones read are of crates
  built on one a task or `staging` had changed, and `serde`.

## How

The event logs' `Phase` lines and the cache's own files. A unit's sources are placed by its `content` digest and those of all it is built on, against
every commit of `staging` and `develop` since 2026-12-25; the time a commit came to `develop` is the branch's reflog. The classes add up to each run's own
`hits` and `misses`. In one directory: `ex.py` (the lines), `g.py` (the digests, 4 min), then `e.py` (the classes); `f.py` reads `files`, made by
`find <cache> -type f -printf '%B@ %T@ %s\n'`.
