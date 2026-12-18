# The express lane's width, 1 against 2 and 3 (2026-12-18)

Load this file when: you are judging or re-measuring `SMALL_DEFAULT` (`L7R_BUILD_SLOTS_SMALL`, `rust/gate/crates/rustc/src/rustc/slot.rs`).

The coordinating session's queuing measurement for the GM's queuing talk (489 `request.md`, 2026-12-18), its lane-width section as it
was written, filed by 489 T57. Window: 2026-12-17T21:00Z to 2026-12-18T15:05Z (18.08 h). Read from the slots' start marks
(`holds.jsonl`), the event logs' `Phase` lines and the sampler's 10 s rows; its scripts were that session's scratch files. The replay is first in, first out, the arrivals as observed, the lane alone with no
overflow.

Two readings to hold apart: the 905 jobs are the builds that took the lane or overflowed from it; the memory rows count lane-class
builds in service in ANY slot, the wide ones included, so they are the observed state nearest a lane two wide, not that lane itself.

## The section as written

```
# 7. Lane width (GM question)
### lane-class = test build/clippy: small+overflow takers and wide/room takers short(<60s) or one-crate jobs 2117 by slot taken {'room': 485, 'small': 810, 'overflow': 95, 'wide': 727} observed pre-take wait s 7668 (small-lane/overflow spans incl.)
  arrivals finding 0/1/2/3+ lane-class builds in service (observed, any slot): {0: 1217, 1: 668, 2: 201, 3: 31} -> would use 2nd place if >=1: 900  3rd place if >=2: 232
  share of window with 0/1/2/3+ lane-class builds in service: None
    {0: '64.6%', 1: '25.3%', 2: '8.5%', 3: '1.6%'}
   lane width 1 replay (FIFO, lane alone, no overflow): total wait 2394759s, jobs waiting >2s 1521, max 3271s
   lane width 2 replay (FIFO, lane alone, no overflow): total wait 10111s, jobs waiting >2s 314, max 168s
   lane width 3 replay (FIFO, lane alone, no overflow): total wait 654s, jobs waiting >2s 40, max 51s
### as above plus cargo-test runs (check) of those kinds jobs 3197 by slot taken {'room': 668, 'wide': 1624, 'small': 810, 'overflow': 95} observed pre-take wait s 9873 (small-lane/overflow spans incl.)
  arrivals finding 0/1/2/3+ lane-class builds in service (observed, any slot): {0: 1680, 1: 1043, 2: 418, 3: 56} -> would use 2nd place if >=1: 1517  3rd place if >=2: 474
  share of window with 0/1/2/3+ lane-class builds in service: None
    {0: '58.4%', 1: '27.3%', 2: '11.5%', 3: '2.8%'}
   lane width 1 replay (FIFO, lane alone, no overflow): total wait 9219662s, jobs waiting >2s 2496, max 6743s
   lane width 2 replay (FIFO, lane alone, no overflow): total wait 29300s, jobs waiting >2s 847, max 218s
   lane width 3 replay (FIFO, lane alone, no overflow): total wait 1320s, jobs waiting >2s 76, max 61s
### only builds that took the lane/overflow (slot-small class) jobs 905 by slot taken {'small': 810, 'overflow': 95} observed pre-take wait s 1574 (small-lane/overflow spans incl.)
  arrivals finding 0/1/2/3+ lane-class builds in service (observed, any slot): {0: 743, 1: 149, 2: 13} -> would use 2nd place if >=1: 162  3rd place if >=2: 13
  share of window with 0/1/2/3+ lane-class builds in service: None
    {0: '85.1%', 1: '14.0%', 2: '0.7%', 3: '0.1%'}
   lane width 1 replay (FIFO, lane alone, no overflow): total wait 15892s, jobs waiting >2s 229, max 225s
   lane width 2 replay (FIFO, lane alone, no overflow): total wait 171s, jobs waiting >2s 7, max 56s
   lane width 3 replay (FIFO, lane alone, no overflow): total wait 1s, jobs waiting >2s 0, max 0s
## memory (sampler anon GiB; header prices a lane-class build <=1.42 GiB; kill ~9.3 GiB) by number of lane-class builds in service at the sample (set 1)
  0 in service: samples=4049 anon med=2.21 p90=3.77 max=5.97 | shared.used (all containers) med=2.85 p90=4.49 max=6.98
  1 in service: samples=1564 anon med=3.32 p90=4.59 max=6.03 | shared.used (all containers) med=4.01 p90=5.65 max=7.08
  2 in service: samples=524 anon med=3.93 p90=4.96 max=5.91 | shared.used (all containers) med=4.77 p90=6.16 max=7.06
  3+ in service: samples=98 anon med=3.87 p90=4.74 max=5.40 | shared.used (all containers) med=4.84 p90=5.73 max=6.63
  >=2 lane-class AND both wide held: samples=559 anon med=4.02 max=5.91
   samples with anon>=5.4 GiB overall in window: 34 of 6235 ; overall anon max 6.03 ; shared.used max 7.08
Lane-width reading (replay is FIFO, open loop, lane alone with no overflow, so it is GUESS-grade): 
- Builds that actually took the lane or overflowed (905 jobs): 85.1% of the window with none in service, 14.0% one, 0.8% two or more. 162 arrivals (18%) found the lane held (2nd place would be used); 13 (1.4%) found two held (3rd place). Replay waits: width 1 15.9k s (229 jobs over 2 s; observed was 1.57k s because 95 of them overflowed into a wide slot), width 2 171 s, width 3 1 s. So a 2nd place saves about 15.7k s against a no-overflow lane, but only about 1.4k s against the observed lane-plus-overflow; the 3rd place saves ~170 s more.
- Broader class (adding wide/room takers that were short or one-crate; 2,117 jobs): 900 arrivals (43%) found at least one lane-class build running, 232 (11%) found two or more. Width 1 cannot carry this set (replay does not drain); width 2 replay 10.1k s and width 3 0.65k s, against 7.7k s observed pre-take wait (they used wide/room places). Only width 3 beats the observed on this set, by ~7.0k s, and it frees wide places that the 24k s of real wide waiting needs.
- Memory: anon peaked at 6.03 GiB in the whole window (shared.used peak 7.08 GiB, kill line ~9.3). With 2 lane-class builds in service: anon median 3.93, p90 4.96, max 5.91 GiB; with 3+: max 5.40; with 2+ lane-class AND both counted wide held: max 5.91 (n=559). So the observed concurrency of two to three lane-class builds (beside wide builds) never took the container past 6.03 GiB; a wider lane adds at most ~1.42 GiB per place by the header's price (GUESS: not measured per place here), which on a 6.03 peak stays under 9.3 only to a total of about 2 extra places beyond what ran.
```
