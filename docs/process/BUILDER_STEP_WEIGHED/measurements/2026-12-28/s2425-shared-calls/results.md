# A builder's calls shared out by when each command ran (S2425, 2026-12-28)

Question: how far was the day's table of steps wrong in giving a call whole to the first command it names, and what do the rows read from such calls say once
that is left out?

**Answer.** By more than half for `make decide`: 186.2 minutes for 118.1, of which its runs' own lines hold 97.0. A run followed over several calls was
counted once for each, so `make rust-test` stood at 116 s a run for 155. Five rows' `takes` change, `make task-add` the most, from 1.02 to 0.56.

## The day, 07:09Z to 15:45Z (`runs.py`, `runs.txt`)

| command | whole: calls | minutes | s each | shared: runs | minutes | s a run |
|---|---|---|---|---|---|---|
| `rust-test` | 593 | 1145.7 | 115.9 | 445 | 1153.1 | 155.5 |
| `guard-messages` | 200 | 313.3 | 94.0 | 176 | 311.3 | 106.1 |
| `decide` | 511 | 186.2 | 21.9 | 565 | 118.1 | 12.5 |
| `plan-delta` | 9 | 4.1 | 27.1 | 21 | 5.9 | 16.8 |
| `task-add` | 148 | 77.6 | 31.5 | 148 | 55.7 | 22.6 |

The runs' own lines begin at 07:08Z that day. `runs.py` was written apart from the program, and over the whole day so far the two agree: 279.7 minutes of
`make decide` in both, over 965 runs in one and 966 in the other, asked a little later.

## One run on a quiet machine (`quiet-alone.py`, `quiet-alone.txt`)

As `quiet.py` of `../s2311-should/`, the same days and load, but of the calls that name one command alone. In brackets the calls.

| command | whole calls, as the row stood | alone, as it stands now |
|---|---|---|
| `rust-test` | 15.92 (170) | 16.06 (165) |
| `task-add` | 1.02 (112) | 0.56 (94) |
| `hooks-test` | 9.88 (4) | 7.49 (3) |
| `guard-messages` | 20.26 (87) | 21.95 (75) |
| `plan-delta` | 2.36 (34) | 1.89 (26) |

The other rows of commands were not read from calls: `decide`, `plan-section`, `wait-reply`, `switches` and `builder-next` by hand or taken apart, `crate-checks` by its phases.

## What it does not show

- The five are clock time still, not processor seconds, and what else such a call did beside its one `make` (a `cat`, a `grep`) is in them.
- They are not read from the runs' own lines: no call since those lines began ended at a load under 22.
- A run followed over several calls on a quiet machine counts as several in `quiet-alone.py`; its lines did not say.
- A run ended early writes no lines, so its call is still given whole.
