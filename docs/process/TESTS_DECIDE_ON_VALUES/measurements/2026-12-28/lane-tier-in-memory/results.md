# What a described world spends its time on, and what of it was mended (S2348, measured 2026-12-28)

**The finding.** The tests of `lane_tier` that run on the git in memory did start processes: 1,990 `make` a run, each `make -n` of a check, most in
a world with no Makefile. S2324 counted git alone and took the rest for none. In the git in memory itself, a file looked for by its id had every
file held hashed again, 34% of the instructions of the test the title names. Both are gone, and a described world now stops the test at a
program it does not know.

## Old and new, the 425 tests outside `e2e`

S2345 landed while this was built and holds two parts of it, in its own form: a log's dates worked out where asked, and a tree's top read from the
disk once. So the change is counted twice: over the code it began from, and over staging as it then stood, S2345 in it (`staging`, `with S2348`).
S2370 then landed the ids worked out once, in its own form, which stands: of the fall in instructions of the last two columns, that part is now
S2370's and was not counted apart. The `make` starts and the directories are this change's alone.

| | began from | first form | staging | with S2348 |
|---|---|---|---|---|
| `make` started in a run | 1,990 | 378 | 1,989 | 378, in worlds that hold a Makefile |
| calls to the C library that ask the disk or start a process, in a run | 2,286,000 | 1,836,000 | 1,886,000 | 1,761,000 |
| of these `statx` / `realpath` / `mkdir` | 769,000 / 103,000 / 53,000 | 526,000 / 26,000 / 28,000 | 535,000 / 22,000 / 53,000 | 476,000 / 22,000 / 28,000 |
| instructions, 36 tests spread over the crate (`sample.txt`), child processes left out | 2,927 million | 2,061 million | 2,884 million | 2,149 million |
| processor seconds a run, by turns, the middle | 91.3 of 7 | 61.0 of 7 | 103.0 of 4 | 80.7 of 3 |
| wall seconds a run, by turns, the middle | 28.8 | 21.9 | 50.0 | 26.9 |

`make how-sure MATTERS=20% LESS=1`: CANNOT TELL for the processor seconds of both pairs (-71.7 to +15.6; -49.9 to +17.9), at loads of 75 to 175
(`turns.txt`) and 56 to 79 (`turns-on-staging.txt`) on 22 cores; the lists hold wall, user and system seconds. The counts do not move with the
load. The named test, `one_bad_change_among_six_is_bisected_by_prefix_and_ejected`, took 747 million instructions before and 428 million in the
first form, by callgrind on it alone. S2324's title gives 483 million; how that was counted is not recorded.

## What the described world stops at

With the stop and an empty list, 15 tests of the twelve crates that stand on `told.rs` stopped: at `false` (7), `date` (4), `sh` (3) and
`timeout` (1). `false` is now answered, the three others are named, and the twelve crates pass. The 47 other starts of a run outside `make`
(31 git, 5 rm, 4 bash, 3 sh, 2 env, 1 grep, 1 cat) come from tests on no described world, or from inside a script or program so started.

## What it should take

What a test is about, by its source: 173 worlds, 303 commits and hand-ins and 144 steps of the tier are written in the crate's 430 tests, and
helpers make some several times over. So each of the 425 is given a world of its own, two hand-ins and two steps. How many pieces each needs is
read from the fixture (`World::made`, `World::hand_in`) and, for a step, a GUESS; the seconds of a piece are what `shim.c` measured on the loaded
machine, so both sides bear the same load.

| what a test needs, and why | a test | a run | each | seconds |
|---|---|---|---|---|
| questions to git: 10 to make a world (`init`, two settings, a commit, three refs, the coordinator's tree), 7 a hand-in, 12 a step (the tips, what lies between them, what it changes, the tree set to it, the move) | 48 | 20,400 | 3 looks at 8 microseconds, 10 of computing | 0.7 |
| files written: 9 a world, 3 a hand-in (the file, its ref, the tree's HEAD), 8 a step (three lines of the log, the attempt, the tree's files, a ref) | 31 | 13,200 | 92 microseconds, opened, written, closed | 1.2 |
| directories made: 8 a world, 4 for the steps | 12 | 5,100 | 45 microseconds | 0.2 |
| names taken away at the test's end | 43 | 18,300 | 47 microseconds | 0.9 |
| small files read, 15 a step | 30 | 12,750 | 30 microseconds | 0.4 |
| `make`, two for each of the 50 tests in files whose worlds hold a Makefile, since its recipe is what they ask | | 100 | 9 milliseconds | 0.9 |
| the code under test | 2 steps | 850 | 2 milliseconds, a GUESS | 1.7 |

Together 6.0 processor seconds a run, 14 ms a test; S2324's sum came to 5.7 s. It takes 80.7, 13 times above. An earlier form of this sum gave
10.0: it took the program's own counts of files and directories for the need, and left the `make` starts out.

**The rest, 74.7 s**, by the same counts (`shim.c`, one run of 60.8 processor seconds, its `make` starts not in them):

- Calls to the C library, 20.9 s where some 3 are needed: 476,000 `statx` for 61,000, 58,000 files opened to write for 13,000, 28,000
  directories for 5,100, 68,000 names removed for 18,000.
- `make`: 378 starts for 100, some 2.5 s.
- Computing, the other 40 s where some 2 are needed. The tests ask 82,000 questions of the git in memory where some 20,000 are needed, and the
  test build is not optimized: with the git in memory alone at opt-level 2 the named test falls from 428 to 257 million instructions. No one
  cause is left in it: the costliest one command, `diff`, has 5%.
- What is left, some 16 s, is the distance between that one run and the middle of those by turns.

All of it goes on in S2421.

## The git in memory at opt-level 2, turned down

| | opt-level 0 | opt-level 1 | opt-level 2 |
|---|---|---|---|
| processor seconds to compile it from nothing, three times | 20.0 20.2 7.3 | 91.4 49.9 117.8 | 95.1 77.3 59.6 |
| the same with coverage | 21.8 11.0 21.5 | 59.7 83.2 40.7 | 128.6 112.6 124.6 |
| processor seconds of one run of the tests | 72.6 | not run | 47.2 |

- It was compiled 112 times in the two days from 2026-12-26T10:00Z, and served from the compiler cache 81 times (`count.sh`). At some 61 s more
  each that is 114 minutes, and its own test program, compiled 52 times, would cost more besides.
- `lane_tier` was tested whole 171 times in those days, runs beside other crates and red ones too (the 113 of `walls.sh` are green and of it alone): at 25 s less each, 72 minutes. What the other crates that build on it would save was not
  measured. A builder would also wait some 12 s longer for each change of the git in memory.

## How it was measured

- `run.sh` runs a built test program as `make rust-test` does; `turns.sh` two of them by turns, 8 threads; `prof.sh` the sample under
  callgrind. `shim.c`, loaded before the C library, counts each call and its processor time. `compile.sh` compiles the crate alone.
- `make` starts were counted by a stand-in on the `PATH` that writes a line for each start, as S2301's `spy.sh` does.
- `walls.sh 2026-12-26T10:00Z 2026-12-28T10:00Z`: 113 whole runs of over 1 s, middle 13 s.
- The scripts name the scratch paths of the day (`/tmp/standalone-s2348-*`, the tree `b4`).
