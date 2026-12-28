# What moved before each green of the checks that compile nothing (2026-12-27, S2230)

`python3 -I runs.py <since> <until>`, over the builders' transcripts: the greens with no `CRATE=` that followed another green of the same
builder, by what it wrote between the two, as its edits and commands show.

| from (UTC) | to | such greens | nothing seen | the standalone task's file alone | the rest |
|---|---|---|---|---|---|
| 2026-12-26 17:00 | 12-27 03:00 | 280 | 46 | 41 | 193 |
| 2026-12-27 03:00 | 12-28 03:00 | 128 | 14 | 11 | 103 |

The 373 of S2221 counted commands that only named `make builder-checks`, in a report or a commit's message.

`python3 -I events.py`, over the event log of the standalone tasks: a green run that compiled nothing took a median of 27.7 s in the first
of these windows (482 runs, 263.8 min) and 5.0 s from 2026-12-27 03:00Z to 12-28 01:50Z (102 runs, 15.9 min), the load lower then and
S2202 landed near its end. So what is saved is some 5 s a run and, where the run stood alone in its command, the builder's turn.
