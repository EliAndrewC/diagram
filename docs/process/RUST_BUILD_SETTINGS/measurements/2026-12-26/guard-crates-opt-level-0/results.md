# The guard's other seven crates at opt-level 0 against 2 in test builds (S1906, 2026-12-26)

`l7r_guard_command_rules` went to 0 before them (S1594). A `git clone --shared` of `9d736f8688` with a target of its own, load 23 to 46,
toolchain 1.87.0. Outside libraries at 2 on both sides and kept, as the crates the guard shares with the gate were. One run a level.

`build.sh`, each crate's test build in the order given, none of the seven compiled before. A crate built on others compiles those as well
where no crate above it in the table had, so the rows add up and one row alone is not that crate's own cost.

| test build, processor s (user) | at 2 | at 0 |
|---|---|---|
| `run_state` | 142 | 32 |
| `upkeep` | 133 | 12 |
| `session` | 110 | 5 |
| `builders` | 193 | 34 |
| `questions` | 143 | 9 |
| `tree_rules` | 94 | 22 |
| `l7r_guard` | 370 | 56 |
| all seven | 1,185 | 170 |

`suite.sh`, four runs a level by turns, load 30 to 39 (`suite.txt`):

| suite, processor s (user and system), mean | at 2 | at 0 |
|---|---|---|
| `run_state` | 6.8 | 7.8 |
| `upkeep` | 7.3 | 10.2 |
| `session` | 3.0 | 3.2 |
| `builders` | 17.2 | 16.7 |
| `questions` | 4.5 | 4.8 |
| `tree_rules` | 6.6 | 9.3 |
| `l7r_guard` | 4.8 | 4.6 |
| all seven, a round | 50 (36 to 59) | 57 (49 to 67) |

The same tests pass at both levels. One of `tree_rules` fails at both in the clone, run with a home that has no git name.
A rebuild after one edit was timed on 2026-12-23 and costs about the same at both (`../command-rules-opt-level-0/results.md`, its end).

How often: the seven were built alone for 40 s or more 215 times from 2026-12-23 to 2026-12-25, in 713 minutes of builds, and their tests
ran in 1,474 steps, 224 minutes (the same page, `steps.py`). So a build from nothing comes once in 7 test steps. It saves about 145 s
of processor a crate, where 7 runs of a crate's suite are about 7 s dearer together.

Expected (GUESS): 86% off builds that took about 230 minutes a day is 150 to 200 minutes a day, less some 10 for the suites.

What it should take: `command_rules` compiled 19.4k lines in 18 s at 0, so the seven's 93.6k lines should take 87 s. They take 170, 2.0
times above. The rest is each family compiled a second time as a library, for the crates above it.
