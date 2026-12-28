# What one `make decide` takes, and what it took it for (S2304, 2026-12-28)

Question: where did `make decide`'s processor seconds go, and what does it take once they are cut?

**Answer.** It takes 1.6 processor seconds in place of 6.0, and 2.2 seconds of waiting in place of 7.4, at the middle of eight pairs. The
program's own time went to patterns searched over the whole plan and its archive, some 10 MB, and to git asked 27 times.

| | before | after | the difference, 19 times in 20 |
|---|---|---|---|
| processor seconds, user and system | 6.0 | 1.6 | -10.1 to -0.7: BETTER |
| seconds waited | 7.4 | 2.2 | -10.2 to -0.9: BETTER |
| git calls | 27 | 11 | counted |
| the review's bundle | 5.7 MB | 136 KB | counted |
| memory of the largest process | 71 MB | 88 MB | one run each |

What it prints for the reviewer is the same, word for word, but for the bundle's name.

## Where the program's time went

Instructions, by `make callgrind`; no such trace of the old program was taken.

- The first form of this work ran 19.8 billion, and took more user time than the old program (3 pairs). Of those, 9.6 billion were its own fault: the
  answers were read again for the ids they name at each of some 3,000 history entries. They are read once now.
- Another 6.8 billion were patterns with a word boundary searched over the plan, its archive and the task lists: the decisions 3.1, the
  Approach blocks 2.3, the sections that stand apart 0.6, the task boxes 0.6, the procedures 0.2. Each is now asked only of lines that open as a match must.
- It runs 4.4 billion now: 0.8 to say whether another block is owed a review, 0.7 to read the ids of the history headings, twice.

## The attempts at the same files

Of 88 attempts that reviewers found left out in 25 tasks, 4 stand in an entry that names a file of the work or cites a folder of measurements
holding one. Lists of 5 entries at the median, 27 at most. By the tasks whose commits changed two or more of the same files: 23, in lists of 23 at the
median and 229 at most. Run again an hour later, over the 94 attempts then on record: 4 and 25.

## Method

- `times.txt`: S2227's work laid into a clone at 8088bb0852, `make decide T=S2227` run there by the old program and the new one by turns, eight
  times each, at a load of 58 to 75; compared by `make how-sure` (`LESS=1 MATTERS=1`). Git calls are counted by `GIT_TRACE`.
- `by_name.py` and `by_commit.py`: the kept `left_out` rows of `l7r-plan-reviews/standalone-tasks.json`, each task's commit, and the histories.

## What it does not show

- The clone stands on the slower overlay disk, which makes git dearer than in a pool tree, so both sides lean high.
- One task's section was tried. One that is refused stops earlier and takes less.
- The least of the eight was 0.8 processor seconds and the most 4.4: the machine was shared, and a quiet one was not to be had.
