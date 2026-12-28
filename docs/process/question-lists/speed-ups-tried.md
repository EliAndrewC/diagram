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

Seen since (2026-12-28, S2449), and why question 8 now turns down a program built at another `opt-level` for a trial: S2373's builder set `opt-level = 3` on
four crates, before its change and after, and waited 35 minutes on the builds, at a load of 38 to 93 on 22 cores, for parts of 0.02 to 1.4 processor seconds.
