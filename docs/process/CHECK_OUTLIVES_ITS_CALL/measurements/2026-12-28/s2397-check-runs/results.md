# What the runs of make builder-checks ended as (2026-12-28, S2397)

In an empty scratch directory, `python3 -I calls.py 2026-12-28T12:30 2026-12-28T21:40`, then `second_asks.py` with the same two times;
`kinds.py` with them stands alone. They read the event log and the builders' transcripts: 807 runs in 174 tasks, 4.6 a task.

| a run ended | runs |
|---|---|
| green, with tests | 254 |
| green, no test run: documents asked, the crates' greens kept or no crate named | 279 |
| red before a compile: process-idents, md-size, format or make-lists | 145 |
| red in a build or a test | 85 |
| refused for a conflict with `staging` | 27 |
| the green still stood, nothing ran | 17 |

Of the greens with no test that followed a green, 205 were the builder's own ask. In 41, in 38 tasks, no call of the builder's lies between the
end of the first run and the start of the second, 1 to 15 s later: `last-run.sh` asked again by itself, for documents that `make
builder-checks` had asked again already. Their median is 9.7 s, 10 minutes in all. S2609's own output, read whole, shows both asks in one call.
One of the 41 ended red: S2609's at 19:24Z, on a conflict with `staging`, which the hand-in finds as it applies the work.

`own.py` and `cost.py` of S2312, over the same hours: 39 runs refused for a test naming no rule, 15 of them only for tests whose
builder had just written them with none; 25 for an assert's message on its own line.

Bounds: a run is matched to a call by its time, to 1.5 s. Four more pairs with no call seen between lie 48 to 492 s apart, or overlap, and are
not counted: a call that names a script is not found. S2501, which ran the command to measure it, is left out. That the first green held
the documents of all 41 is read from the code, which gives none otherwise, not from each run.
