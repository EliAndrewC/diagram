# What stands around each question to the git in memory, and the tier's tree made without the pool (S2421, measured 2026-12-28)

**The finding.** Of the instructions of the 36 tests that S2348 sampled, 54% were spent under a question to the git in memory, and nearly half of those went
round git's own answer: the place of every repository looked at again, 8 KB cleared for each small file read. Another 12% made the tier's
tree through the pool, once a test, for tests that ask nothing of the pool.

| | before | after |
|---|---|---|
| instructions of the 36 tests (`../lane-tier-in-memory/sample.txt`), child processes left out | 2,142 million | 1,614 million |
| of these under the git in memory's `placed_in` | 1,101 million | 797 million |
| questions the 36 tests place there | 6,948 | 6,190 |
| `statx` in a run of the crate, outside `e2e` | 479,000 | 327,000 |
| files opened to write in a run | 58,400 | 38,300 |
| files opened to read in a run | 224,000 | 208,000 |
| `make` and other programs started | 452 | 452 |
| processor seconds a run, by turns, the middle of 5 | 94.5 | 75.1 |
| wall seconds a run, by turns, the middle of 5 | 41.7 | 34.2 |

`make how-sure MATTERS=10% LESS=1` on the processor seconds: CANNOT TELL, though each of the five after (70.8 to 78.9) is below each of the five
before (80.3 to 99.4), at loads of 68 to 109 on 22 cores (`turns.txt`: wall, user, system, load). The counts do not move with the load.

**What it should take**: 6.0 processor seconds a run, by the sum in `../lane-tier-in-memory/results.md`, not worked out again: of its 425 tests one is
gone, and two were added in another crate. It takes 75.1, 12.5 times above.

**The rest, 69 s**, not taken apart in seconds. By the instructions left in the 36 tests: 44% under the questions, 157 a test where some 48 are
needed, since a test of one decision runs whole steps of the tier; 5% in `ask::no_words_of`, which reads the whole environment for each `make -n`
asked; 3% in `shared`, which copies a repository's history to each of its trees at every write; no other cause was looked for. It goes on in S2457.

**How it was measured**: `run.sh`, `prof.sh` and `shim.c` of `../lane-tier-in-memory/`, their paths set to this task's scratch; the two built test
programs by turns, 8 threads.
