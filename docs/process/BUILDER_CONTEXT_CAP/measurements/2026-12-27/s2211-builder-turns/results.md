# Where a builder's turns go (S2211), 2026-12-27

Two of our own tools cost a builder about three turns a task: the bar on what one call may read, and the 30,000 characters at which the
harness cuts the opening read of the rules. Both are changed with this record. The largest part, from the first `make decide` to the
hand-in, is left to S2210 and S2212.

How got, read-only over the pool trees' transcripts written since 2026-12-26T17:00Z: every session whose brief says `KIND=fix` and that
took 15 turns or more, a turn being one assistant message. A small task is one whose commits on staging hold 1 to 10 code lines, tests
left out. `python3 phase.py`, `ref.py` and `sim.py` print the tables; `turns.py` and `cls.py` are what they stand on. The trees go on being
written, so a later run counts more sessions: 353 were there for the refusals, 359 for the phases. I read 20 of the 25 small ones turn by
turn, one line a turn.

| turns a builder, by phase | 25 small tasks | all 359 |
|---|---:|---:|
| reading before the first edit or check | 7.9 | 8.1 |
| work to the first `make decide` | 6.6 | 11.8 |
| the first `make decide` to the last hand-in | 10.0 | 11.7 |
| after it (the report, the last message) | 2.8 | 3.2 |
| all | 27.2 | 34.9 |

These are one builder's own turns; `make pace` counts all of a task's agents, so its figure is higher (55.8 in its look of 2026-12-27T22:19Z).

| caused by our own tools, a builder | 25 small | all 353 |
|---|---:|---:|
| calls the read bar refused | 1.72 | 2.60 |
| turns holding one | 1.48 | 2.07 |
| openings cut at 30,000 characters (cut outputs in turns 0-2) | 0.96 | 0.98 |
| turns that read the opening again | 1.16 | 1.27 |
| calls refused for a guard file written from the shell | 0.44 | 0.40 |

The refused calls asked 11,461 bytes at the median, 20,792 at the third quarter. By `sim.py`, the bar at 24,000 bytes while the context is
under 100,000 tokens lets 56% of the small tasks' refused calls through and 60% of all, and leaves 0.72 and 0.87 turns with one. No small task
passed the cap: their contexts peaked at 125,030 tokens at the median and 187,119 at the 90th percentile. Of all, 35 of 353 passed it.

Limits: `sim.py` replays old refusals, and builders may now ask for more at once. A turn holding a refusal is not always a turn lost, since
other calls beside it may have run: 1.04 turns a small task were refused whole, by any guard.
