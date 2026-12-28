# Would a brief that names the code files save what a builder reads? (S2552, 2026-12-28)

**No.** A list made from the title, the rule's PROCESS lines and git log names 13% of the files a builder goes on to edit. Even a
perfect list would spare some 2% of the code read and never edited: builders find the place at once, and read the rest after it.

## What a list would have named

Twenty tasks, drawn evenly from the 540 standalone tasks whose commits of 2026-12-26 to 12-28 changed a Rust file. The list was made by a
script, as the tree stood before each task's commit, and set against the code files that commit changed.

| | 20 tasks | 60 tasks |
|---|---|---|
| code files edited | 192 | 621 |
| named in the list's first ten | 24 (12.5%) | 81 (13.0%) |
| of the names in that list, edited | 24 of 197 (12%) | 81 of 588 (14%) |
| tasks with one edited file or more in the first five | 12 | 40 |
| tasks with every edited file in the ten | 1 | 2 |
| named anywhere by the three sources, uncapped | 55, among 1,400 names | 205, among 6,177 names |

By source, uncapped, for the twenty: the title 22 of 192, git log 41, the rule's PROCESS lines 3. The last row is a bound: no
other order of the same names passes 29% (33% for the sixty). Much of what the title gives is a path it spells out, which the builder has already.

## What a perfect list would have spared

The first kept transcript of a builder for each of the twenty, all found. Code its commands read, in tokens (characters / 3.3, a GUESS):

| | k tokens |
|---|---|
| of files the task edited | 401 |
| of files it did not edit | 414 |
| of these, read before any edited file was open | 8 (2%) |
| of these, of a file the list would have named | 36 (9%) |

Eighteen of the twenty read no other code file before one they went on to edit. What they read next is how the code around it works, and no
list of files to edit takes that away. A list that is 88% wrong would itself send them to files they do not need.

Of the 414, 330 came from commands that search or list, or that do so beside a read, and 84 from plain reads. That is a lead, not looked into.

## How it was measured, and what it does not hold

    python3 -I trial.py <repo> 2026-12-26T00:00 2026-12-28T17:00 20 <dir>    # trial.txt; 60 for the second column
    python3 -I reads.py <dir>                                                # reads.txt
    python3 kinds.py <dir>                                                   # the last paragraph's split

- The order of the names (its weights) is a GUESS, and was not tuned. The uncapped row does not depend on it, but does on the six nearest commits taken.
- New files are left out of those edited. Files are told by the paths a command spells, so a loop or a glob is not seen.
- A command that names several files has its output split evenly over them. One that names an edited file among others counts as having opened it.
- A later builder of the same task was not read.
