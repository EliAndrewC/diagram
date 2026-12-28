# The speed-up list tried on five past cases

Load this file when: you change a question of [speed-ups.md](speed-ups.md), or ask what the list has been seen to catch. Whoever
answers the list need not read it. It was moved here from that page on 2026-12-28 (S2307), its words unchanged.

Done on paper on 2026-12-25, from the records of five speed-ups that went wrong or fell short. Questions 4 and 8 were partly
written from the first, which proves little. The other four were chosen because no collected question names them.

| Case | What went wrong | Caught by |
|---|---|---|
| **The limit on compilers** (477 T628) | Each build was given a fixed share of three compilers. Builds of changed code at promotion then took 3 to 5 times as long. | **4**, then **8** |
| **The slow stop** (477 T249) | The hook that ran when the session stopped took 10 to 33 seconds, and was to come under 2. After the work it still took 6.4 in the middle case, and a second task was filed the same day. | **8** |
| **Building ahead** (451 T316) | A builder's tree was to be built before the builder needed it. On a quiet machine that cut a build from 7.7 seconds to 0.1. On 2026-12-23, 155 were started and 14 built anything. | **5**, if a busy day is counted |
| **Building with less optimizing** (477 T691) | The code built sooner and ran slower. One package's tests took about three times the processor time, and a test with a time limit failed. | **6** |
| **The seven-hour-old pass** (501 T60) | A test's earlier pass was used again because its files had not changed. The test also read the state of the machine. Run afresh it failed, and the wrong change was blamed. | **7** |

What the trial shows:

- **All five were caught, but that says less than it seems**: the line in question 7 about kept results was written with the last case
  in mind.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long nine answers take. That needs real use.

# The three times, tried on five more

Done on paper on 2026-12-28 (S2557), before question 5 asked for them: the closed speed-ups whose question 8 says that less time came than was
expected, read from their own files in `specs/closed/standalone-tasks/`. S1763 and S1796 are left out: what fell short there was memory.

| Case | Expected, and what came | Would the three times have caught it? |
|---|---|---|
| **S1768** | 3 s of 7.0. It read 7.0 s at a load of 48 and 2.2 at 20 | **Yes**: the old build alone fell by a third between those loads |
| **S1606** | 2 s of 23 to 43 for 500 files, not shown | **In part**: the quiet time would show most of the step elsewhere, one rustfmt a file; the spread was the load's |
| **S1757** | 0.09 s of a call's 0.122; 0.06 came, for the old build took 0.078 two hours later | **In part**: the old time was not the step's own. Both were read at a load of 27, so load alone does not explain it |
| **S2345** | 20 s of 55; 7.5 came | **Yes**, read of the part changed: half of 3.64 million calls at its own 6 microseconds, and the 8% of regexes, are about 15 s. **No**, read of the whole step |
| **S2237** | 51% and 47% by lines; 38% and 31% came | **In part**: the part changed is the compiling of the lines, and the linking and reading beside it, which do not shrink, had no time on record |

Two are caught outright. Read of the whole step it was one, so question 5 asks for the times of the part changed. An estimate wrong about how a step
is made still passes; for that there are questions 3 and 8.
None of the five had a quiet time on record.

Seen since (2026-12-28, S2449), and why question 8 now turns down a program built at another `opt-level` for a trial: S2373's builder set `opt-level = 3` on
four crates, before its change and after, and waited 35 minutes on the builds, at a load of 38 to 93 on 22 cores, for parts of 0.02 to 1.4 processor seconds.
