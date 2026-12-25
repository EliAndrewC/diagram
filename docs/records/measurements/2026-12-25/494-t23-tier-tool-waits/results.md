# 494 T23: the correctness tier's tool-build waits after 477 T706

Measured 2026-12-25 by `python3 -I tier_waits.py` in this directory (its output `out.txt`), over `<git common dir>/l7r-events/*.jsonl` and
`l7r-lane/lane.jsonl`. It counts as 477 T706's `slotwait.py` does, which gives the same totals over the same windows. A wait is a `slot-wait`
`Phase` line of the check tree; one with no `crates` key is a tool build's. The after half starts at check-3002 (2026-12-17T09:07Z), the first
snapshot whose `build-slot.sh` holds `critical-wait`. It ends at check-3358 (2026-12-20T05:03Z), the first with 494 T22, after which a build
waits for a compiler token and no longer for a place. Every snapshot in each window is counted, none sampled.

## The waits, which the tier's run waits on

| window | snapshots | tool waits | min | min a snapshot | longest | tool builds | wait a build | cargo waits |
|---|---|---|---|---|---|---|---|---|
| before, as 477 T706 measured it | 15 | 20 | 32.9 | 2.19 | 362 s | 22 | 90 s | 0 |
| before, on to the fix | 18 | 42 | 110.1 | 6.12 | 1332 s | 48 | 138 s | 0 |
| after, the first 15 | 15 | 36 | 9.2 | 0.61 | 49 s | 69 | 8 s | 0 |
| after, to 494 T22 | 356 | 257 | 175.0 | 0.49 | 592 s | 508 | 21 s | 332, 173.2 min |

Suites run side by side, so some waits overlap. With each overlapped minute counted once, the four rows read 2.19, 6.06, 0.36 and 0.34 min a
snapshot.

- Tool-build waits fell 78%, from 2.19 to 0.49 min a snapshot, and from 90 s to 21 s a tool build.
- The tier's cargo waits, none in the before window, came to 0.49 min a snapshot. Both kinds together: 0.98 min against 2.19.
- The before window is 15 snapshots in three hours, and the load on the two sides was not matched, so the size of the fall is approximate.

## The pre-warm builds killed, which ran beside the work

A killed build is a `prewarm` line of code 137 that ran under 890 s (a hung one is killed at 900 s).

- To 494 T22: 78 builds, 47.8 min of compiling thrown away, median 29 s, longest 197 s. A wait of the check or land tree stood at 76 of the 78.
- 6 more followed, the last on 2026-12-20 at 09:13Z: 84 in all, 51.0 min.
- The kept pre-warm logs hold 6 "yielded to a build on the critical path" lines. Each matches one of these builds by tree, crate and seconds.
- The first kill came at 2026-12-17T13:59Z, after the first 15 snapshots had ended (12:53Z). Their fall to 0.61 min owes nothing to a kill. The
  critical slot and the pre-warm's holding back from new builds came in the same commit, and these figures do not part the two.

## The link repairs, which a builder waits on

11 `link-heal` lines fall between the fix and the last pre-warm (2026-12-24). Nine had no killed pre-warm in their tree in the 24 h before.
The other two do not trace to one:

- b4, 494 T35, 2026-12-18T21:22Z, 299 s: `rust/guard/shared`, the killed crate, was built whole at 17:23Z, 20:56Z and 21:15Z. The builder's own
  `rust/guard` build then failed (code 101), just before the repair.
- b7, T07, 2026-12-19T21:55Z, 296 s: `rust/guard` was built and tested many times after the last kill (10:31Z). Two of the builder's own
  `rust/guard` builds failed (code 101) just before the repair.

So no link repair is laid to a yielded pre-warm.

## What it settles

Neither half of 477 T706's falsifier is met: the waits are lower, and no link repair followed from a kill. The critical take stays. The
yield needs no ruling: 519 T77 took the pre-warm out on 2026-12-24. `critical-wait` itself still has a reader, a run that keeps its place from
one build to the next (`stay.rs`). No lever is priced here.

After 494 T22 the same lines time a wait for a token, so they are no after half. For the record, tool waits were 0.76 min a snapshot on
2026-12-20 and 21, and 0.00, 0.09 and 0.10 on the three days after.
