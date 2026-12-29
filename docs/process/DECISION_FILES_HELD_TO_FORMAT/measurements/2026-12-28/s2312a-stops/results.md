# What stops make builder-checks before it compiles, once S2312 was on develop (2026-12-28, S2312a)

`python3 -I <script> 2026-12-28T13:02 2026-12-28T23:50` over the builders' transcripts; `old.py` takes the repository before the times
and the commit read as now after them, here 5a3e52967e.

By `reds.py`: 1,383 calls (a run asked again as it goes on is a call each time), 119 of them ended by a check that compiles nothing.

| the red | runs | alone in its run |
|---|---|---|
| a test that names no rule | 37 | 24 |
| an assert's message on its own line (S2700 has since mended part) | 24 | 11 |
| a task id in a `why.md` | 14 | 8 |
| a setting that cites no decision | 11 | 3 |
| a history bullet with no label | 6 | 2 |
| a file over its size | 1 | 0 |
| a stale `refs.json` | 0 | 0 |
| the output shows no cause | 39 | 39 |

From 07:51Z to 13:02Z, by the same script, 41 runs were stopped, none that shows its cause by a stale `refs.json`. The check writes each list
the change can move and names it `written:`. It refuses a stale one only where a changed file is named by the problem and the list is not one
the change moves, and no run read shows that.

By `ids.py`, the 14 runs with a task id: 8 had written it in parentheses of ids alone, 6 in a sentence. Of the 8, S2179's is wrong by the
builder's own mend, which reworded a sentence: 7 runs. The mends of those read cut the parentheses and nothing else.

By `old.py`, the tests refused for naming no rule: 256 sessions ran the checks, 34 were refused so (13 in 100). 19 runs asked only tests their
builder had just written, 12 only tests that stood before, 4 both.

| the test, once a session and decision | how it stands at 5a3e52967e | tests |
|---|---|---|
| stood before the work | names no rule, no entry covers it: the citation went elsewhere | 103 |
| | covered by an `untested_by_design` entry | 39 |
| | names a rule of the decision | 1 |
| new | names a rule of the decision | 30 |
| | names another's | 10 |
| | gone, or its work not on `staging` | 22 |
| | an entry, or none | 5 |

Bounds: 39 stopped runs were piped through a filter by their builder, so their cause is not counted. That the citation went elsewhere is
read from the check, which would refuse such a test otherwise, not from each file; work not yet handed in counts there too.
