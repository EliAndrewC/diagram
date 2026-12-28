# What `make builder-checks` does around its format (S2501, 2026-12-28)

Question: what are the 2.0 s a run that the format step spends before it formats, and what of them can go?

**Answer.** Two readings of the whole tree, one before the format and one after, by `last-run.sh --state`, made whether or not a file was
written. S2361 had made each cheap by the afternoon; S2501 makes them only where a file is written. The step's one line now spans the program whole.

| 2026-12-28, UTC | runs | lead s | formatting s | tail s | median whole s |
|---|---|---|---|---|---|
| the day to 20:20 | 811 | 1.52 | 0.38 | 2.18 | 2.69 |
| from 16:00 | 218 | 0.38 | 0.16 | 0.57 | 0.80 |

- By `runs.py` over the event log (`runs.txt`): means but for the last column, of the runs with a tool's start on both sides. The tail holds the recipe's
  own shell to the next tool, and a second reading of the tree where a file was rewritten.
- S2361 was committed at 11:27Z and reached the builders' trees by the kept build and their merges, hours later: the lead fell between 15:12Z and 16:10Z. That it was S2361
  that did it is read from what it changed and not shown apart: the machine was less loaded too, the formatting falling with it.
- **The reading**: `last-run.sh --state` took 0.22 to 0.33 s in nine runs, 0.28 at the middle, 0.33 processor seconds, at a load of 40 (`state.txt`): two are 0.57 of the 1.11 s mean.
- **The rest of the lead**: six questions to git, 0.03 s together by git's own trace of `make builder-checks`, and the program's start.
- **After**: S2501's build, asked in this tree over nine changed files, all known or left as they were: 0.27, 0.31 and 0.38 s from start to answer, at a load of 41 to 45.
  A fourth, its first start, took 1.9 s and rewrote two files.

**What it catches.** 68 of the day's 953 runs were red at the format. Each would have waited for a slot, 17 s in the mean, and compiled, 9 s at the median when
red (S2274): 0.43 minutes. The log does not say which of its three faults a red was.

**Not shown**: the whole over a day of builders, which the look at S2501's figures reads.
