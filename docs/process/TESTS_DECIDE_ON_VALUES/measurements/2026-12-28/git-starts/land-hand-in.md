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
the building of regexes; the kernel's 19 of the 46 s it does not see. S2345 took it up, below.

## What lay under them (S2345, 2026-12-28)

The 329 tests outside `e2e` modules, one at a time, on develop's code and on the change: `<test program> --test-threads=1 --skip e2e`, in the
environment of `land-hand-in.sh`.

| | before | after |
|---|---|---|
| instructions, `valgrind --tool=callgrind --collect-systime=nsec` | 34.3 billion | 18.7 billion |
| system calls, the same run | 3,643,552 | 1,811,249 |
| processor s, by turns, load 41 to 86, before the last mend (one reading of the git directory a line) | 57.9, 61.2, 55.8, 51.1, 55.0 | 50.2, 52.6, 46.5, 43.9, 47.6 |
| processor s, by turns, the whole change | 50.4, 64.5, 53.9 | 45.2, 48.1, 52.5 |
| of them the large move, alone | 7.5 user | 1.2 user (before its last mend) |

The program's own children take 1 s of it. `make how-sure` on the eight runs of each side: 55.4 to 47.9 in the middle, BETTER, by 0.8 to 14.4 s.

The system calls by caller, from the same two runs (the rows of instructions say so):

| what | before | after |
|---|---|---|
| the large move, instructions | 14.3 billion | 1.6 billion |
| a log pattern built for each commit, instructions | 1.5 billion | once a pattern |
| `outermost_goal`, the walk up `/proc` | 501,228 | one walk, 84 |
| `common_git_dir` and `common_dir`, the git directory | some 989,000 | 113,339 for the first |
| of them for the 5,973 lines logged | 858,723 in 22,035 readings | 107,455 in 5,973 |
| that line's own tree directory, its real path | 48,824 | 0 |
| `state::read`, `is_dir` for each file listed | 165,560 | 0 |
| `state::read`, `read_link` for each file listed | 44,041 | 0 |
| the real path of each command (`placed_in`, now `real`) | 208,352 | 53,041 |
| existence of each repository, at each question (`standing`), kept | 47,323 | 47,323 |
| the same asked again (`moved::found`) | 42,371 | 595 |

**What they should take.** Counted by callgrind's calls of each function on the change: 37,834 questions of the git in memory
(`l7r_held_git::output`, 737,556 system calls), 720 scratch directories (`TempDir::new`; 81,989 calls to remove them), 332 hand-ins
(`run_named`), 5,703 phase lines (`hand_in_span`), 700 builds of a pattern, nested ones among them. GUESSES: 15 calls a question, 250,000 to make and remove
the directories, 180,000 for the hand-ins' own reads, 350 patterns needed and 1.5 s for them, 6 microseconds a call (200,000 `os.stat` in Python took 7.2 each).

**Against 491 T46's figures.** Its 9.3 s for the crate's 312 tests (2026-12-24) adds up each test's least of 14 passes, and no whole pass after T46 is
recorded; for T41's tests such a sum was 4.1 s where whole passes took 7.8 to 43.7 s. By instructions, 37 of the 39 tests of `T41.tsv` that give them took 3.65 billion then, 2.70 before
this change and 2.33 after; the crate's other tests have no count from then. The one that closes a feature grew from 305 to 1,632 million, spread over what a close reads. The large move came
later, with S1924 (2026-12-26).

**The counts fell by a half, the seconds by a seventh.** The calls saved were cheap ones. What is left is flat: a sampler on the
processor's timer (10,475 samples) puts no function of ours above 5.7%, and 71% under the 332 whole hand-ins that these tests run.
