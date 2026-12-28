# Why a task's second builder was started, and what it read again (S2546, 2026-12-28)

The runs are S2536's: every builder started from 2026-12-27T16:00Z to 12-28T16:00Z, 409 of them. A run is a second or later
one where a builder of the same task was started before it in that day. **Price** is S2536's: tokens weighed at their list price. The cause is read
from the last words of the builder before it and its own brief, by `why.py`; all 67 pairs were also looked at by eye.

| what started it | runs | price M | middle run k |
|---|---|---|---|
| the one before stopped at the context cap | 38 | 32.8 | 824 |
| it waited for another task and built nothing | 7 | 5.8 | 674 |
| it ended mid-work under the cap, no reason said; 4 of the 6 within a minute of 2026-12-27T19:40Z | 6 | 4.5 | 657 |
| the closing half of a task split on purpose | 5 | 3.4 | 563 |
| the batch it was handed in with was red | 7 | 2.3 | 310 |
| a light tree's hand-in was turned back | 4 | 1.6 | 409 |

## After a stop at the cap

- **They do not begin from nothing.** The middle one edits at its fourth call after the opening; all 38 together had spent 5.3 M by then.
- **What they read again**: the tree's diff 2.4 M and files the one before had read 1.4 M, 3.8 M in all, 11.7% of their price. That is an upper
  bound: a call that prints a diff beside other text is counted whole, and some of it had to be read.
- **What the handoffs say**: of 28 named by a task of S2000 on and a session, 12 have a heading on what was read, found or known
  (`grep -LiE '^#+ .*(read|learn|facts|know|found)' S2*-*-*-*-*.md` in `l7r-handoffs` lists the other 16). The cap's refusal asked for
  what is done, what is left, the files touched and the next command.
- **The rest is work still to do**: a third of their price is spent in editing calls.
- **Two handoffs were denied**: S2304's briefs of 06:35Z and 07:13Z said `it left no handoff` in one line and named the handoff in another. The first
  line's reader took a file named by its task alone only where its opening held the tree's whole path.

So the saving here is at most 3.8 M a day, 0.8% of it, not the 50 M that the second builders cost.
