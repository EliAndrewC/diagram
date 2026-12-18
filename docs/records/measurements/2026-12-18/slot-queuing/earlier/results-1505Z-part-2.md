# Build-slot queuing measurement, part 2 (part 1 is `results-1505Z.md`)

# 4. Small lane
 slot-small lines code counts (0 lane,2 overflow,1 none): Counter({0: 866, 2: 174})
 slot-small span (wait for it) s by code: {0: 688.0, 1: 0, 2: 642.4}
 slot-tell codes (0 told alone/1 not): Counter({1: 2631, 0: 1119}) by make top [(('prewarm', 1), 1118), (('builder-checks', 1), 1109), (('builder-checks', 0), 889), (('land', 1), 183), (('check-tier', 1), 154), (('rust-test', 0), 83)]
 hold marks slot=small 866 overflow 96
 lane waits (type A to a small hold): n 57 s 1049.7 median 6.6
 overflow waits: n 13 s 223.9
 wide(slot=wide) holds, steps build/check/lint, by short/single:
   total 1671 own<60s 1598 ( 96 %) single-crate & compiled<=1: 1485 either 1624
   of own<60s, tell code: Counter({None: 904, 1: 691, 0: 3})
    build own<60: 700 hold-min 142.1
    check own<60: 891 hold-min 79.8
    lint own<60: 7 hold-min 1.9
   their slot waits: n 112 wait_s 2917 mean 26.0
   own<60s AND told alone (code0) yet wide: 3
   test-build-only own<60s: 700 of 764
# 6. Utilization
## 6 utilization over 18.08 h; counted wide holds (wide+overflow) held at once, share of time: {0: '29.0%', 1: '23.9%', 2: '47.1%', 3: '0.0%'}
   with room slot counted too: {0: '28.0%', 1: '17.3%', 2: '30.5%', 3: '23.9%', 4: '0.2%'}
   room alone: {0: '67.5%', 1: '32.4%', 2: '0.1%'}
   counted wide hold-minutes 1282.7 = 59.1 % of 2 slots x window
   unmatched wide holds with no end (excluded): 61 of 3593
## 6b sampler (10 s rows, load1 = 1-min load average; cores 22) by counted wide holds at sample time; n rows 6235
   0 held: rows=1851 (30%) load1 mean=5.8 med=1.1 p90=16.3 | cpu_some stall s/s mean=0.03 p90=0.02 | rustc mean=0.4 | anon GiB mean=1.19 | mem_full s/s mean=0.001
   1 held: rows=1447 (23%) load1 mean=21.0 med=15.9 p90=41.3 | cpu_some stall s/s mean=0.11 p90=0.46 | rustc mean=3.3 | anon GiB mean=2.78 | mem_full s/s mean=0.010
   2 held: rows=2937 (47%) load1 mean=21.6 med=18.0 p90=34.7 | cpu_some stall s/s mean=0.09 p90=0.34 | rustc mean=4.4 | anon GiB mean=3.48 | mem_full s/s mean=0.017
   not-both (0 or 1 held): load1 mean 12.5 med 9.05
   both held (2): load1 mean 21.6 ; share of rows load1>22 cores: both 32 % vs not 18 %
# Replay of the wide queue (open loop: arrivals as observed, no feedback from shorter waits)
## wide-kind A-wait seconds by counted wide holds held at that second (sampled 1 s): {0: '4s 0%', 1: '1567s 6%', 2: '23422s 94%'}
jobs 4281 observed wait total s (wait before mark) 24001 kind medians {'build': 7.9, 'tool-build': 20.2, 'prewarm': 6.2, 'lint': 24.0, 'cover-build': 88.9, 'check': 1.9, 'guard-cases': 97.8}
  FIFO (arrival order): total wait 11154936s (185916 min); jobs waiting>5s 3763; by own bucket <30 s:8718451s, 30-60 s:1242688s, 1-3 min:997996s, 3-10 min:195802s, >10 min:0s
  shortest-first, oracle (own duration known): total wait 1029481s (17158 min); jobs waiting>5s 2607; by own bucket <30 s:70410s, 30-60 s:24443s, 1-3 min:140958s, 3-10 min:793669s, >10 min:0s
  express by kind-median prediction <30 s first, else FIFO: total wait 5227468s (87124 min); jobs waiting>5s 3691; by own bucket <30 s:3060951s, 30-60 s:613209s, 1-3 min:1281952s, 3-10 min:271356s, >10 min:0s
  shortest-first by kind-median prediction: total wait 3189752s (53163 min); jobs waiting>5s 3028; by own bucket <30 s:1152228s, 30-60 s:404452s, 1-3 min:1293667s, 3-10 min:339405s, >10 min:0s
servers 3
  FIFO (arrival order): total wait 20032s (334 min); jobs waiting>5s 518; by own bucket <30 s:12037s, 30-60 s:3651s, 1-3 min:3231s, 3-10 min:1112s, >10 min:0s
  shortest-first, oracle (own duration known): total wait 13233s (221 min); jobs waiting>5s 418; by own bucket <30 s:5384s, 30-60 s:2884s, 1-3 min:3547s, 3-10 min:1418s, >10 min:0s
  express by kind-median prediction <30 s first, else FIFO: total wait 19206s (320 min); jobs waiting>5s 520; by own bucket <30 s:11076s, 30-60 s:3457s, 1-3 min:3625s, 3-10 min:1048s, >10 min:0s
  shortest-first by kind-median prediction: total wait 16399s (273 min); jobs waiting>5s 441; by own bucket <30 s:8296s, 30-60 s:2998s, 1-3 min:3765s, 3-10 min:1341s, >10 min:0s
Read of the replay: the 2-server FIFO replay does not calibrate (queue grows without bound at ~75% offered load, open loop), so ignore the "servers 2" results; the 3-server replay (counting the room slot as a third place, which it is 24% of the time) gives 20.0k s FIFO against 24.0k s observed pre-take wait, the nearest to the real system. Under it: oracle shortest-first 13.2k s (-34%), shortest-first by kind-median prediction 16.4k s (-18%), express for predicted <30 s only 19.2k s (-4%). Kind-median predicts poorly (CV 1.5-2.1 within kind).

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

# Five lines
1. Slot queuing is real but small: 479 builder-minutes of true slot wait (270 of them builders) in 18.1 h against 4,281 wide-kind holds; 94% of wide-kind wait seconds fall while both counted wide slots are held (47% of the time), the rest is polling/room. The other 41% of booked "slot wait" is the token pool (type B), not a slot.
2. Throughput limit, evidence is mixed: 29% of the time no wide slot held and 3,728 tree-minutes free under the cap, so slots did not stop builders from being started; the waits fall on short builds (own <30 s: 54% of wait seconds, 5.9 s waited per second compiled) while builds over 3 min wait 0.14 s per s.
3. Wide hold durations are very uneven (CV 2.1 overall, 5.1 s median, p90 59 s, max 521 s; tool builds p90 165 s, coverage build median 75-141 s), which is the setting where shortest-first helps.
4. In the 3-place replay, oracle shortest-first cuts total wait ~34% (20.0k to 13.2k s); predicted by kind only ~18%, an express lane for predicted <30 s only ~4% (the predictor is weak; test builds and tool builds vary 10x within kind). A tighter predictor (crate count and compiled count, known before start for single-crate) is untested.
5. 96% of wide test-build/test-run holds (1,598 of 1,671 on slot=wide) ran under 60 s and 1,485 were single-crate with at most 1 compiled; only 3 were told alone (code 0) yet went wide, so the lane's class test rarely admits them (691 told "not alone"); widening the lane to 2 places mostly matters for the 162 observed collisions, while moving more short builds off the wide queue is a telling (kept/alone.rs) question, not a width one.

# Could not measure
- Ready-and-unheld tasks per minute (no readable history); only free-under-cap trees.
- Hold ends for 260 marks without a Phase line; which exact flock slot (slot-0/1) a hold used (marks say wide, not index); the true cause of the wide holds whose mark precedes the Phase start by up to 60 s (mark inside the wait line, e.g. b9 tool-build 21:03:26 vs wait 21:03:07-21:03:56).
- Closed-loop effects of any ordering change (a shorter wait moves later arrivals), memory per extra lane place (only the header's 1.42 GiB), the room slot's gating at each moment.
