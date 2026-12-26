# Validation's lint: one call a family tried, one place a run taken (S1781, 2026-12-25)

Load this file when: you are changing how validation's lint compiles or waits, or trying again to lint a crate family by one cargo call.

**The answer.** The lint gave its build place back at every pass and stood in line for it again. Of the lint's seconds after the coverage
beside it had ended, the only ones validation waits on, 35% went to that: 5,547 of 16,016 s over five days, 18 minutes a day at the most.
So a critical run's lint now keeps one place from its first pass to its last. The call the task line suggested, one strict clippy call
for a whole crate family, was no faster and is not taken.

## Where the tail's seconds went

`python3 -I tail.py <git common dir> 2026-12-18 2026-12-23` (`tail.txt`) reads the landing tree's step lines: 74 lint runs, 49 of them
still going when the run's coverage had ended.

| | seconds |
|---|---|
| the lint after the coverage, 49 runs | 16,016 |
| of it, beside a wait for a place (368 waits, 731 crates) | 5,547 |

- In the worst run the lint went on 58 minutes past the coverage, 26 of them waiting, in 56 waits.
- "Beside a wait" counts any wait of the landing's tree, so a test build's beside the lint is in it: the 35% is the most it could be.
- S1778 found 46 runs and 315 minutes by its own cut of the same lines; this one finds 49 and 267.
- The rules for who goes first changed on 2026-12-25 (S1716), and no landing has run since 2026-12-22, so today's waits may be shorter.

## What is left once the waits are gone

- The tail took 327 s a run (16,016 s over 49 runs) for a mean 15 crates, and 214 s with the waits taken out: 14.3 s a crate.
- One held place, below, took 8.2 to 9.3 s a crate (14 crates in 114.7 and 129.6 s), so 15 crates should take 123 to 139 s.
- Nothing here explains the rest, about 83 s a run (214 less 131, the middle of the two): at the most 14 minutes a day over the 49 runs of
  five days. S1812 found it to be the machine's load (`specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1812-lint-seconds/results.md`).

## One call a family against a crate at a time

`tried.patch` is the build tried, against d3f31bbf1b; `pairs.sh` ran it and develop's build on the same crates, four of which others are
built on touched before each run. One build place was held over all the runs, so none holds a wait. A run just after one of the other kind
compiles more, so the second of two alike is the one to read. `one-place.txt`, 14 crates of main (9a7fb23c19), all clean:

| | first s | second s | processor s, second |
|---|---|---|---|
| one call a family | 89.7 | 143.4 | 84 |
| a crate at a time | 131.4 | 114.7 | 81 |
| one call a family, again | 126.8 | 163.8 | 125 |
| a crate at a time, again | 156.1 | 129.6 | 122 |

- **No faster**: 143 and 164 s against 115 and 130. The same units are compiled, about 60; the crates stand in chains, and with other
  trees building there were few compilers free to work side by side.
- **Slower where most crates are red** (`mostly-red.txt`, 15 crates of develop, 12 of them red): 293.3 s against 172.3, one run each, each
  taking its own places. Every red crate was compiled twice. 41 of the landing's 79 lint runs from 2026-12-18 on had a red crate. The patch
  reads red crates out of the joined call to mend that; that form was not timed on red crates.
- 497 T98's pair for the lint FIX (551.7 s against 935.0) is one pair with the slow side first, and its two joined warm-ups took 679 and
  728 s. It also saves the fix's waits, which this comparison leaves out on purpose. It is not judged here.

**Limits.** The machine was busy throughout (loads of 12 to 48), and equal work took up to twice the processor time from run to run. The
tried build was compiled without the release build's optimizing, which costs it some seconds in reading the tree.

## What was decided

- **Taken**: one place for a critical run's lints. The saving is read from the log above and not yet seen: validation is switched off.
- **Turned down**: one call a family for the strict lint.
- **Not measured**: what other critical builds wait while the lint keeps its place. It holds one of eight, and the same compiling is done.
- **Reopens**: `docs/process/COMPILER_PLACES_SHARED/history.md`, "A critical run's lints keep their place".
