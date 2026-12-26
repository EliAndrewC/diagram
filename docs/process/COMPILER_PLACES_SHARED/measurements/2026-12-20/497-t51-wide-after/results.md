# One-crate builds told wide after 497 T46 (497 T51, 2026-12-20)

Load this file when: you are judging the slot telling of `rustc/kept/alone.rs` (`slot-tell`, its `wide` field) after 497 T46, or
re-measuring it.

Window: 2026-12-20T06:00Z to 21:55Z (15.92 h), the 8 pool trees (`/.worktrees/b<n>`), read from the event logs' `Phase` lines. 497 T46
reached `develop` at 04:34Z; from 05:00Z to 06:00Z b2, b4 and b6 still ran the old telling (47 builds told wide with no `wide` field,
`out-from-05.txt`), so the window opens at 06:00Z. It is 16 hours, not the day the task line asked: the figures below are rates an hour.

Command: `python3 -I tell.py 2026-12-20T06:00Z 2026-12-20T21:55Z` (output `out.txt`). No replay: since 497 T46 each `slot-tell` line of
code 1 names why in its `wide` field, so the script joins each one-crate `build` or `check` line to the `slot-tell` line of the same tree
and crate within 3 s before it, and to the `slot-wait` lines inside its span, as 497 T46's `why.py` did. A build's `compiled` field is
the crates it compiled; the 68 told wide with none (50 min) all ended in code 101, a failed build, and are left out of what follows.

## Told wide, compiled one crate

| | builds and checks | minutes waited | an hour | minutes an hour |
|---|---|---|---|---|
| before, 2026-12-19T18:21Z to 12-20T03:00Z (497 T46's record) | 939 | 574 | 108.6 | 66.4 |
| after, this window | 98 | 51 | 6.2 | 3.2 |

A fall of 94% in count and 95% in minutes an hour. A further 20 builds told wide compiled nothing (12 min).

Why, by the reasons each `wide` field names (a build counted once, by its set of reasons):

| why | builds and checks | minutes waited |
|---|---|---|
| a path dependency's sources moved | 38 | 37 |
| a workspace file, the compiler or the build's words moved | 18 | 7 |
| a file's time (a dependency line's or a path crate's) | 26 | 5 |
| no record | 10 | 2 |
| more than one of these (3 of them naming a dependency's sources) | 6 | 0 |

So the 38 told wide because a path dependency's sources moved since its key, yet compiled only their own crate, are 73% of the minutes
left: cargo found that dependency already built, by a build whose key the telling did not take. The first 12 are listed in `out.txt`
(b1, b2, b5; `rust/gate/crates/lane`, `land`, `arbiter`, `rustc`, ...).

## Told short, compiled more than one crate

1 of 3,166 one-crate builds and checks told short: b4's build of `rust/gate` at 15:46:33Z compiled 15 crates, 40 s of work, in the
small lane. 497 T46's replay foretold 21 in its 8.65 h. The reopening bar in `docs/process/audits/build-slot/part-1.md` (over 5% of the
builds told alone compile more than one crate) stands at 0.03%.

## Told wide, compiled more than one

305 builds and 85 checks, 293 minutes waited: rightly wide, as before.

## How far to trust it

The join is 497 T46's (a telling within 3 s of its build, same tree and crate); a telling with no build line after it is not counted.
`compiled` is cargo's count of crates it compiled, so a build told wide whose dependency another tree's cargo was compiling at the same
moment is not told from one whose dependency was fresh.
