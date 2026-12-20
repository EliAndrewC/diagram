# Who held the compiler tokens while a quick build waited (497 T94, 2026-12-20)

Load this file when: you are judging or re-measuring a quick build's wait for its first compiler token
(`rust/gate/crates/rustc/src/rustc/slot/pool.rs`), the lending of idle tokens, or the ninth token (497 T96).

Window: 2026-12-20T05:25Z to 11:40Z, pool trees, after 494 T22 (tokens lent) and before 497 T91. From a tree's root:
`holders.py <from> <to> [<kept.json>]`; `out.txt` is its output, a row for each of the 85 late waits.

## The answer

A quick build waits behind long builds still, and most often behind the tokens they GREW by, not behind another lane build.
Of the six tokens a quick lane build may start on, on average over its 62 waits past 30 s:

| held by | tokens | the most of them in |
|---|---|---|
| a token a running build grew by (or idle, see below) | 3.5 | 43 waits |
| a long-class build's first token, the build over 30 s; 80% of it tool builds | 2.1 | 19 |
| a lane build that itself ran over 30 s | 0.16 | 0 |
| a lane build of 30 s or less | 0.15 | 0 |
| pre-warms and short long-class builds | 0.05 | 0 |

The 23 late waits outside the lane read the same: 2.9 grown (the most in 14), 2.6 a long build's first (9), 0.13 a long lane build.
So the task line's guess, a lane build whose one crate compiles long, was the main holder in none of the 85. A lent token comes back when
its cargo has no crate ready, not when one rustc ends (497 T91), so the lane's own two stand lent for minutes.

## What mends it

497 T96, being built as this was measured: a ninth token that is a lane build's first and is never grown by. Replayed over the lane's waits:

| the ninth token | quick waits past 30 s | minutes waited an hour |
|---|---|---|
| none (as measured) | 62 | 16.3 |
| held to its build's end (T96) | 11 | 3.2 |
| given up after 30 s | 2 | 2.2 |
| given up after 15 s | 0 | 1.4 |

With T96 the task line's shape becomes the limit: 100 of the ninth token's takers ran over 30 s. Over the window 161 of 1,159 lane builds did,
147 of the lane's 284 token-minutes. That mend needs T96's `token-quick`, so it is filed to follow it, and nothing is built here.

## How far to trust it

- The logs keep no ledger of tokens. A first token is told by a running build's Phase line. "Grew by" is what is left of the six, held or
  idle; the sampler says held: 7.4 rustc live on average over 3.8 builds running (313 samples, eight live in 190).
- Which token a build held, 2-3 or 4-7, is not in the logs, so "the lane's own two" cannot be split from the common four. A critical build
  may hold one of the six too: 1.2 ran on average, counted apart, its tokens inside "grew by".
- The lane's figures match the task line's (62 late waits, 10.4 of 16.3 min an hour, 195 s). Outside the lane this counts 23 of 287 where the
  line has 13 of 268, and 7 told wide where it has 10: a different join of waits to builds. The order of the holders does not turn on it.
- The replay is OPTIMISTIC and no forecast: it gives the ninth token whatever the memory in use, where T96 leaves it near the kill line; "given
  up" assumes one of the eight is there to trade for at that second; the other waits stay as they were. T96's own line records another
  replay, of the whole pool, that gave the ninth token 0.8 of 24 measured minutes; the two disagree, and only the live figures settle it.
