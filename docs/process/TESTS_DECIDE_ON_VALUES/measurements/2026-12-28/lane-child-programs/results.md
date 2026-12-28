# What two tests of `lane` start, before and after they were mended (S2347, measured 2026-12-28)

By `count.sh` on the crate's built test program, `spy.c` loaded before every program each test starts: it notes each start and each fork by name.

| test | before | after |
|---|---|---|
| `quiet_job`, a filing that failed in a script that went on | 169: 10 `make`, 18 `bash`, 13 `grep`, 10 `dirname`, 70 forks of shells | 82: 7 `make`, 11 `bash`, 6 `grep`, 31 forks of shells |
| `make builders-set`, in `lane::tests::e2e` | 62: 29 `git`, 13 `sh`, 3 `make`, 6 times the test program again | 23: 3 `git`, 13 `sh`, 3 `make` |

Processor seconds, the programs' too, old and new by turns, twelve times, at a load of 40 to 44 (`turns.txt`: the first test old and new, then the
second old and new). The middle: 0.69 to 0.34, and 0.71 to 0.23. `make how-sure` on the sums, 1.40 and 0.57: BETTER, by 0.8 to 0.9.

What is left of the first is 7 `make`s, each with the stand-in's shell, `env`, the recipe's shell and, where a note is written, `grep` and `mv`.
