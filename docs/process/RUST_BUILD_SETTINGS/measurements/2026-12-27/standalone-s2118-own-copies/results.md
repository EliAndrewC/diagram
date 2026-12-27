# Why a builder's tree missed libraries that stood in the compiler cache (S2118)

2026-12-27. **Answer**: a library an earlier task compiled past the cache stays in the tree once its text has landed, in other bytes than the cache's
copy, and the key of every crate built on it holds those bytes. With that one library taken away, all of them are served.

## Seen in the logs

`l7r_os` at one text (`content` 6fc162c6743f) was compiled by S2083 in b9 at 01:31Z, as its own crate. No later build in b9 up to 02:23Z compiled or asked for it
again. In that time seven other trees (`check`, b4, b5, b7, b13, b14, b16) were served it. In b9 S2101 then had 0 hits and 12 misses, S1698 1 and 7 (the
one, `l7r_tree_walk`, is not built on `l7r_os`), S1765 0 and 26.

## The trial

Two scratch clones of `9c0b00f34f`, `p` in promotion's place and `q` in a builder's, and a cache of the trial's own. The build is `l7r_check_rounds`'
tests with what they stand on. Run once each, at a load of 30 to 60, so read the counts and not the seconds. `.rmeta` files by the first of their sha256.

| step (`missed.sh`) | `l7r_os` | `l7r_records` | keys | hits, misses |
|---|---|---|---|---|
| p: a new text of `l7r_os`, through the cache | 50ec1b | 4da4df | 3 new | 0, 3 |
| q: the same text, compiled as the task's own | efc270 | c68033 | none | 0, 0 |
| p: a new text of `l7r_records` | 50ec1b | 1699f1 | 0b99d8 | 0, 1 |
| q: the same, as the next task, which changed neither | efc270 | 4900d5 | 905ba0 | **0, 1** |
| q: its `l7r_os` taken away | 50ec1b | 1699f1 | none | **3, 0** |

`served-again.sh`, run before it, gave the same for its last step: 3 of 3 served, each library then p's byte for byte.

## How much of the time it is

`replay.js` over the build lines from 2026-12-26T23:01Z to 2026-12-27T15:29Z. A library is known by its content and that of all it is built on.

| compiled in a builder's tree though promotion had built it whole | libraries | seconds |
|---|---|---|
| all | 113 | 1,023 |
| on a copy an earlier task had left, its text noted by then | 91 | 682 |
| the rest | 22 | 341 |

- The 682 s are S1765's 195, S1777's 171, S1455's 135, S1698's 86, S1610's 68 and 27 more. Of the rest, 331 s are S2077's, which changed `rust/Cargo.lock`: its units
  bore another hash, so they were due.
- **Of the five tasks S2118 was filed for, this accounts for S1765 whole and for S2101 in part.** S2101's 12 misses of 01:53Z and 01:57Z stood on the copy above, but
  its tree's texts were none that promotion had built whole, so the replay does not count them. 529 T17 and S2077 (02:08Z) compiled libraries over a text of
  `l7r_records` and `l7r_os` that was new on `staging` and that promotion had not built yet. S2057 asked for 10 libraries and compiled 28 of its own. Those were due.
- The look's `compiled-before-s` compares a crate's own text alone, so it goes on counting such work.
- The replay takes promotion's whole tree as standing; its lines say 54 to 108 of 108.

## Not measured

- What the mend itself compiles more. A library given back makes cargo build again what stands on it: the libraries are served where promotion had them, but a
  test program never is. A task's first build mostly owes those anyway, since its base has moved. `moved-s` of the four-hourly look shows it.

## How it was got

`served-again.sh`, then `missed.sh`, which goes on from the state it leaves; both take the wrapper of b13's target directory as it stood before the mend.
`node replay.js <a tree> 2026-12-26T23:01 2026-12-27T15:29 .git/l7r-events`; its dependencies are that tree's.
