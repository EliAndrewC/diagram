# What last-run.sh takes around make (S2361)

**Figures.** measured 2026-12-28 (tree b14, a make that does nothing, load 55 to 65 on 22 cores)

`count.sh <script> <tag>` runs a script with a stub make: `COUNT=1` lists every program it starts by stand-ins on the PATH, `N=5` runs it five
times to be timed. It ran on the script as S2293 left it and as S2361 wrote it, by turns. The stub and the paths are this trial's own.

| five runs, by turns | clock, s | processor, s |
|---|---|---|
| old, first | 67.1 | 16.0 |
| new, first | 13.5 | 3.2 |
| old, second | 42.2 | 21.2 |
| new, second | 9.3 | 4.0 |

One run started 228 programs before, 48 of them git, and 27 after, 7 of them git. Over 12 runs of the new script the two steps took 0.91 and
0.70 processor seconds at the median, and about 1.3 and 0.9 s of clock.

`moved.pl` reads the runs under `last-run/live` of the pool trees, whose folders are cleared after two hours or more. Of 187 runs of
`make builder-checks` finished from 06:05Z to 11:10Z, 79 were kept; the next run in the tree began on other code after 44 of the rest, on
other documents alone after 57, and on the same after 7. The 44 are an upper bound of code moved while a check ran, some having moved after
its end.
