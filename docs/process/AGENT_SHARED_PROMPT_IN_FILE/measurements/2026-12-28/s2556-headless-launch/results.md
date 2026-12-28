# What a headless launch opens with, and how long its cache is kept (S2556, 2026-12-28)

Claude Code 2.1.358. Price as in S2536: a cache write 1.25 of a fresh token kept 5 minutes, 2 kept an hour; a read 0.05.

**Tried on real launches** (`claude -p --agent builder` with the lane's flags, on the small model, one reply of one word):

| launch | tokens at the first call | written for an hour | for 5 minutes |
|---|---|---|---|
| as it was | 28,448 | 28,448 | 0 |
| `FORCE_PROMPT_CACHING_5M=1` | 28,573 | 0 | 28,573 |
| every agent but the nine a builder starts denied, twice | 22,404 | not kept | not kept |

- The agent list is 20,563 characters as it was and 2,856 after; the opening is 6,044 tokens smaller, 21%, by the small model's count.
- With the list denied, a `message-check` started and answered; a `web-fetch` was refused: "has been denied by permission rule".

**Which agents builders start**: 824 builder runs of 2026-12-26T16:00Z to 12-28, 876 starts of nine types: spec-fidelity 699, message-check 68,
round-arbiter 44, builder-step-check 30, general-purpose 25 (all of one builder, whose plan named them), spec-fidelity-verify 6, source-reader
2, measure-reader 1, source-applicability 1.

**The cache's life, by past runs** (S2536's `split.py`, 2026-12-26T16:00Z to 12-28T16:00Z; a gap over 270 s writes the whole context again):
of 253 runs of agents that are not builders, 226 would have cost less at 5 minutes and 27 more, 15.2 M less in all; no kind of them lost
over the two days. Builders would have saved 0.7 M on the second day; from 12-04 to 12-26 they would have lost 645 M, a third of their price.
No tier-cycle ran in those 24 days, so its gaps are not known.

**What it should save**: some 10 M a day on the cache's life (12-27T16:00Z to 12-28T16:00Z) and 8.7 M on the list: 6,044 tokens at 2, and at
0.05 in each of 12,882 calls of 409 builders. Both are worked out, not measured after.

`launches.py <SINCE> [UNTIL]` prints, by kind of agent, the tokens written for an hour and for 5 minutes, the agent list's characters, the
starts denied and the agents started. On the day to 12-28T16:00Z: 7,502 k for an hour by 90 session-desks, 3,029 k by 13 pace-looks, a
builder's list 20,643 characters, 0 denied.
