# Which of our tools start the most git processes (S1573, 2026-12-25)

The GM asked on 2026-12-25: "Are we still doing inefficient git stuff?" The container was starting 927 processes a second, and the share
that was git was not known. This says how many are git, which tools start them, what each needs, and which are ten times or more above it.

## The answer

**Yes.** Git was started 211 times a second over three windows of ten minutes, about half of all programs started. More than half of
those starts (55%) repeat, word for word, a question the same run had already asked.

**One question is 18% of all git calls**: where does `staging` or `develop` stand? The tools that read the task queue asked it 61,479 times in
30 minutes. One answer for each ranking would do.

**Of the ten largest starters, six are ten times or more above their need.** Four of our tools now have a task each or share one (S1603 to
S1606), `make file-staged` had S1551, and one is not a tool: scripts that sessions write for one measurement. A smaller tool past the ten,
`make impl-check`, is as far above and has S1607.

**The history index keeps its filters.** Git's own housekeeping wrote them again each time it ran. S147 is settled with nothing to build.

## What the 927 counts

The kernel's counter in `/proc/stat` counts threads as well as programs, and the whole host. In these windows it read 912, 883 and 956 a
second. In the container alone:

| | a second | of the starts |
|---|---|---|
| programs and threads started | 854 | 100% |
| threads, at least | 384 | 45% |
| git programs | 211 | 25% |
| other programs, seen | 172 | 20% |
| gone before they could be read, program or thread | 102 | 12% |

The rows add to 102%: a git gone before it was read stands in two of them. Git also starts threads of its own, some 123 a second, so git is behind about 39% of
what the counter shows. The git calls that were read took 5,720 s of processor, 14% of the 39,600 s that 22 cores had. That is a floor.

## The ten largest

Over the 30 minutes, 350,149 git calls were read and placed. "Again" is the share whose exact words the same run had asked before.

| starts it | git calls | share | processor | again | what one run needs, and what it does | ten times? |
|---|---|---|---|---|---|---|
| the tests' own runs | 85,421 | 24% | 193 s | 63% | real repositories, on purpose: one run of the lane's tests made 22,375 calls, 133 of its cases being whole hand-ins. What a case needs was not measured | not judged |
| scripts a session wrote | 69,411 | 20% | 873 s | 54% | one read of many objects. One script made 26,645 `git cat-file blob` calls, seen in the window | yes, no tool of ours |
| the lane worker | 52,849 | 15% | 336 s | 93% | one look at each branch a ranking. 42,296 of its calls are that look | yes: S1603 |
| `make file-staged` | 26,903 | 8% | 573 s | 64% | one read of the tree and one of the history. One run made 15,811 calls | yes: S1551 |
| the follower of a check (`last-run.sh`) | 17,454 | 5% | 676 s | 3% | HEAD, one status and one diff a look; it makes about ten calls | no, about three times |
| `make builder-brief` | 15,772 | 5% | 190 s | 68% | some ten reads. The middle run made 866 calls | yes: S1603, S1604 |
| `l7r-gate.sh` and what it starts | 15,460 | 4% | 417 s | 33% | one or two a run, and that is the middle run. The large ones are the queue's look again | no; S1603 for the large |
| `make builder-done` | 14,403 | 4% | 285 s | 36% | one hash of the files it must compare. Two runs hashed 4,113 and 4,719 files, one git each | yes: S1605 |
| the lane watchdog | 10,843 | 3% | 193 s | 40% | the middle run makes 17 calls, the largest 506 | no; S1603 and S1604 for the large |
| the format of `make builder-checks` | 7,239 | 2% | 30 s | 0% | one read of the changed files. It starts one git a file, 2,081 in the largest run | yes: S1606 |

Just below them: `make task-add` (6,159 calls; one run read the standalone tasks' files some 33 times over: S1604), the `claude` program and
its sessions' own commands (5,781; about half are the program's own looks at the tree, which are not ours to change), and `make
impl-check` (2,825; one git a commit, 604 in the largest run: S1607).

Three rows moved much between windows, by what was at work: the scripts (41,393, 19,804 and 8,214), the tests (4,641, 23,812 and 56,968) and
`make file-staged` (20,946, 4,721 and 1,236). The lane worker did not: 12,059, 16,896 and 23,894.

## What the work should take

The same 500 objects, one git each and then one git for all, at a load of 54:

| the read | one git each | one git for all |
|---|---|---|
| objects by id (`cat-file blob`, `cat-file --batch`) | 1.06 s | 0.05 s |
| files at a branch (`show`, `cat-file --batch`) | 1.16 s | 0.07 s |
| files hashed (`hash-object`, `--stdin-paths`) | 15.4 s wall, 1.7 s of processor | 0.04 s |
| where a branch stands, asked 500 times | 2.0 s | 0.004 s, asked once |

Whether anyone waits on this time was measured for no row. The lane worker and the watchdog run beside the work; a session waits on a
`make builder-brief`, a `make task-add` or a `make builder-done` it runs in the foreground.

## The history index and its filters

`keep.sh` wrote the filters once in a scratch repository and then ran each of git's own ways of writing the index again (git 2.53).

| what ran | the filters after it |
|---|---|
| `git commit-graph write` without the option | kept |
| `git gc` | kept |
| `git gc --auto` and `git maintenance run --auto`, each made to run | kept |
| the maintenance task `commit-graph`, and a fetch that writes the index | kept |
| `git commit-graph write --no-changed-paths` | lost, and `git gc` does not bring them back |

No tool of ours writes the index, by a search of `rust/` and `scripts/` for `commit-graph`. So the one write by hand at 2:29 PM ET stands
until the index is deleted or the repository is cloned anew. Then `git commit-graph write --reachable --changed-paths` has to be run once more.

What they save, on the shared repository: a folder's or file's log took 0.07 to 0.10 s in place of 0.23 to 0.95 s, three paths of the four
tried. For `research/`, which 2,042 commits touch, it was 0.51 to 0.54 s against 0.56 to 0.65 s. The log that the record commands run took 0.24 s of processor
in place of 0.96 s for 9 notes files, and 1.45 s in place of 2.28 s for 40 (middle of five). Commits made since the last housekeeping have no
filters yet: with an index a day and 2,714 commits behind, two of those logs took 0.23 and 0.29 s in place of 0.08 and 0.14 s.

## How it was counted

- `sampler-c.txt` (C, built outside the tree) looks every 0.2 ms, and at each start of git, at the last process number given out, and reads each new
  one from `/proc`. It took about a third of one core of 22.
- **The windows**: 2:36 to 2:46, 2:48 to 2:58 and 3:00 to 3:10 PM ET, load 32 to 65, builders and the lane at work in each.
- **The total found another way**: the kernel told the sampler of 380,651 openings of git's program file. The calls read and placed are 350,149, and
  2,687 more were this measurement's own and left out: 93% together. Before the windows, 265 of 300 known tiny git calls were caught, and 98 of 100 longer ones.
- **What is missed** is the shortest calls, so the counts of `rev-parse` and `cat-file -e` are low, not high.
- **Processor time** is the last reading before a process ended, so it is low, most of all for short calls.
- **Who started it** is the nearest named program above the call. Where a program between had already gone, the call stands under the one above
  that, so some of the format's reads stand under `last-run.sh`.
- The tools' own run logs were not used: they do not record git calls.
- **One afternoon.** The order of the ten follows what was at work, as the three windows show.

Again: build the sampler (`gcc -O2 -pthread -x c sampler-c.txt -o sampler`), run `./sampler 600 > w1.tsv`, then `python3 -I who.py w1.tsv` and `python3 -I groups.py w1.tsv`.
`windows.txt` holds the totals and the grouped rows, `programs.txt` each program by name.
