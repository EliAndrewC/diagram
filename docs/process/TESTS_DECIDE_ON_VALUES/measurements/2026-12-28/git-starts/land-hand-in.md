# The hand-in's tests before and after they were mended (S2313, measured 2026-12-28)

`land_hand_in`'s test program, one test at a time, by `land-hand-in.sh check` (develop's code) and `land-hand-in.sh b7` (the change), at a load of 45 to 80.

| | before | after |
|---|---|---|
| tests | 342 | 343 |
| `git` starts, a script's too | 3,821 | 1,343 |
| of them in `hand_in::confirmed::tests::e2e` | 2,522 in 9 tests | 291 in 4 |
| `git` starts the check in `git_starts.rs` is told of (`told.sh`) | 3,454 | 1,176 |
| processor s, with the stand-ins for programs on the `PATH` | 87.1 | 70.7 |
| processor s, without them, a second run (`nospy`) | 100.4 | 80.0 |

**What is left.** 319 tests that start next to no git take 46 of the 71 s, 0.15 s each, and one test that moves 220 files 5.7 s. 100 starts of
`git rev-parse` took 0.31 processor s. `valgrind --tool=callgrind` over `hand_in::tests::ticks` gives a third to the git in memory and 27% to
the building of regexes; the kernel's 19 of the 46 s it does not see. S2345 holds it.
