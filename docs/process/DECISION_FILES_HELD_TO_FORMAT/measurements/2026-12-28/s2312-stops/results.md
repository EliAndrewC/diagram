# What still stops make builder-checks before it compiles (2026-12-28, S2312)

Over the builders' transcripts of 2026-12-28T02:44Z to 06:45Z, before S2309 landed. `cost.py`, `own.py` and `sizes.py` are
run as `python3 -I <script> 2026-12-28T02:44 2026-12-28T06:45`; `siblings.py` with the repository's path before the two times and the commit
whose citations it reads after them, here a39e8270fc.

By `cost.py`: 63 runs stopped, 38 of them (22 alone) for a test naming no rule, 14 (4 alone) for an assert's message on its own line,
13 (5 alone) for a file over its size. From a stopped run to the next is a median of 55 to 85 seconds in each group. Builders wrote a `#[test]`
in 135 calls, 129 of them Bash, of some 7,000 calls that write or run.

By `siblings.py`, what made the refused tests owe a rule. The check took a test file with one `Asserts` line for code citing that decision:

| the refused run's tests owed a rule | 02:44Z to 06:45Z | 2026-12-27T00:00Z to 12-28T02:44Z |
|---|---|---|
| by such an `Asserts` line alone | 19 runs | 12 |
| by code that cites the decision | 12 | 22 |
| some by each | 6 | 6 |

It is 123 of 236 tests in the first span and 451 of 589 in the second. Over the whole tree the check, mended but not yet passing them,
named some 190 `untested_by_design` entries that no citing code calls for.

By `own.py`, the tests refused, each once a session and decision, by what they said when last written in that session:

| at the last write | tests |
|---|---|
| no rule | 19 |
| another decision's rule alone | 20 |
| a rule of the asked decision | 10 |
| not written whole in the session | 171 |

A line said as a test is written reaches the 19: they stand in 10 of the 38 refused runs, and in 7 every refused test is one of them. At the
median of 69 seconds those 7 are 8 minutes in the four hours. 91 of the 135 calls named a rule in every test they wrote.

By `sizes.py`, the files over their size: 13 runs, 10 of them for a decision's `history.md` (9 for it alone, in 8 sessions) and 3 for
others; from 2026-12-27T00:00Z to 12-28T02:44Z, 7 of 7. It counts a run whose own call showed the refusal; one read from a log by a later call
is left out, so 17 runs is the least. That edit is always the same. 51 commits from 2026-12-24 to 12-28 added a part of a
history (`git log --since=2026-12-24 --diff-filter=A -- 'docs/process/*/history/*.md'`).

The 91 calls were counted by a one-off read of the same transcripts, whose script is not kept.

Bounds: `siblings.py` reads the citations as one commit holds them, not as each run's tree did; the commit before a39e8270fc gives the
same figures. Read from `staging` as it moved on, it gave a reviewer 16 of 37 later the same day. A test written through a variable's name or by an edit that leaves out its `#[test]` line counts as not written there, and the run's
counts of `cost.py` take any size refusal under `docs/`.
