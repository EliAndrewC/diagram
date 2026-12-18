# Build-slot queuing measurement, 2026-12-17T21:00Z to 2026-12-18T15:05Z (18.08 h, 1085 min)

Read-only. Sources: ~/.cache/l7r-build-slots/holds.jsonl (hold start marks, 5,834 in window); /diagram/.git/l7r-events/*.jsonl Phase lines (t0 >= 19:00Z loaded, 22,469 lines, scratch copy qs/ph.jsonl); /diagram/.git/builder-pool.log (take/release replay on b1-b9; final replayed state equals builder-pool.json); /diagram/.git/l7r-events/samples/mem-samples.jsonl (10 s rows, 6,233 in window). Scripts: /home/agent/.claude/jobs/dee7e504/tmp/qs/{main,main2,main3,sim,lane}.py (run `python3 -I`). Per-minute table: qs/perminute.csv. I did not run the make targets (sampler-report etc.); I read the same files directly.

## Method notes that change how to read the numbers
- A hold's end is not in holds.jsonl. Hold duration = mark time to the t1 of the build Phase line (same clone, step, crates/name) whose span contains the mark (Phase may start up to 60 s before or after the mark). 260 of 5,834 marks (4.5%) have no Phase end (killed holders or absent lines; 115 of them critical) and are left out of durations and utilization.
- FINDING: `slot-wait` lines are of two kinds. Type A (664 lines, 28,731 s): the wait for a slot, its end is the hold mark. Type B (1,073 lines, 16,712 s): written AFTER the take, the wait for the first token of the machine job pool (slot.rs `joined`, 477 T700); the hold mark sits at its START. Type C (32, 3,073 s): no hold mark within 3 s either side. Total 1,769 lines, 48,515 s. The sampler's `slot_wait` per-tree-hour (line 6.0) and `make task-time` "waiting on a build slot" count A+B+C together, so ~41% of the booked "slot wait" is not queuing for a slot. Everything below about slot queues uses type A unless said.
- "Counted wide" = hold marks slot=wide plus slot=overflow (the 2 flock slots). The `room` slot (3rd, memory-gated) is reported apart; it is held in 23.9% of the window, so the machine really runs 3 wide builds at times.

# 1. Slots vs ready work
## 1a builders in a slot wait (type A = waiting for a slot; builder trees b1-b9)
   builder-minutes blocked: 270.0 ; all clones incl coordinator/land/check: 478.8 ; window minutes 1085
   minutes with >=0.5 builder waiting (avg over the minute): 182  >=1: 111  >=2: 32 max 4.0
   type B (token-pool wait after take, also a slot-wait line) builder-minutes: 228.7
## 1b pool builder trees (replay of builder-pool.log take/release on b1-b9; final state matches builder-pool.json)
   held-trees distribution (minutes): {0: 270, 1: 85, 2: 215, 3: 193, 4: 109, 5: 36, 6: 79, 7: 49, 8: 45, 9: 4}
   free-under-cap tree-minutes (cap - held, cap 5 until 2026-12-17T23:19:16Z then 6): 3728 ; physical free of 9 b-trees tree-minutes: 6838
   minutes with a free-under-cap tree AND >=1 builder in a slot wait: 117
   count-refused events in window (cap full, a take refused): 2 ; memory-refused: 0
- NOT MEASURED: "a task was ready and unheld". The task queue has no per-minute history I could read; the only direct signal is count-refused (2 events) and memory-refused (0). So the free-tree figure is trees free under the cap, not free-with-ready-work. 270 of 1,085 min had 0 builder trees held; 3,728 free-under-cap tree-minutes against 270.0 builder-minutes blocked on a slot.
- CSV columns: minute, builders in a type A wait (fraction of the minute), type B, held trees, cap, free under cap.

# 2. Hold durations (seconds; CV = sd/mean, population sd)
### counted wide (slot=wide) n=3437 med=5.1s p90=58.8s max=520.5s mean=22.0s CV=2.07
   coverage build n=84 med=74.7s p90=174.2s max=295.1s mean=80.2s CV=0.84
   test build n=764 med=7.2s p90=51.2s max=220.2s mean=20.5s CV=1.59
   test run (cargo test) n=897 med=1.6s p90=15.7s max=165.6s mean=5.9s CV=1.96
   clippy n=10 med=23.0s p90=101.8s max=142.1s mean=45.3s CV=1.03
   tool build n=433 med=20.2s p90=164.5s max=520.5s mean=58.6s CV=1.52
   guard-cases n=27 med=97.8s p90=263.0s max=278.3s mean=106.0s CV=0.89
   prewarm build n=1222 med=6.2s p90=40.6s max=295.3s mean=15.8s CV=1.60
### wide via lane overflow (slot=overflow) n=95 med=0.4s p90=38.0s max=149.5s mean=11.0s CV=2.27
   test build n=95 med=0.4s p90=38.0s max=149.5s mean=11.0s CV=2.27
### room slot (3rd, memory-gated) n=749 med=9.1s p90=84.1s max=254.7s mean=28.3s CV=1.53
   coverage build n=41 med=141.0s p90=184.9s max=254.7s mean=118.4s CV=0.53
   test build n=512 med=10.9s p90=65.7s max=230.8s mean=26.6s CV=1.47
   test run (cargo test) n=183 med=4.0s p90=36.2s max=135.8s mean=12.8s CV=1.63
   clippy n=8 med=21.8s p90=105.8s max=105.8s mean=37.5s CV=0.93
   prewarm build n=5 med=28.7s p90=37.5s max=37.5s mean=21.2s CV=0.67
### small lane n=810 med=0.7s p90=38.4s max=232.1s mean=11.4s CV=2.18
   test build n=809 med=0.7s p90=38.4s max=232.1s mean=11.3s CV=2.18
   clippy n=1 med=117.9s p90=117.9s max=117.9s mean=117.9s CV=0.00
### critical n=483 med=23.5s p90=111.6s max=325.1s mean=42.6s CV=1.28
   coverage build n=2 med=71.5s p90=235.6s max=235.6s mean=153.6s CV=0.53
   test build n=222 med=16.6s p90=75.8s max=214.1s mean=30.0s CV=1.26
   clippy n=76 med=26.7s p90=96.1s max=302.4s mean=48.5s CV=1.31
   tool build n=152 med=35.5s p90=128.4s max=325.1s mean=55.6s CV=1.08
   guard-cases n=31 med=2.0s p90=179.5s max=213.1s mean=47.8s CV=1.49
### all wide-kind (wide+overflow+room) n=4281 med=5.6s p90=62.0s max=520.5s mean=22.9s CV=1.96
### counted wide + overflow n=3532 med=5.1s p90=57.2s max=520.5s mean=21.7s CV=2.08
hold-minutes by kind counted wide+overflow {'test run (cargo test)': 88.5, 'test build': 279.0, 'tool build': 422.9, 'prewarm build': 322.0, 'coverage build': 112.2, 'clippy': 7.5, 'guard-cases': 47.7} sum 1279.9
# 3. Who bears the wait (own duration = the hold that follows the wait, mark to Phase end)
## waits in window 1769 total s 48515
 type A n 664 s 28731 med 20.8
 type B n 1073 s 16712 med 4.5
 type C n 32 s 3073 med 73.0
 A by hold slot: Counter({'wide': 401, 'room': 147, 'small': 57, 'critical': 46, 'overflow': 13})
 B by hold slot: Counter({'wide': 370, 'small': 338, 'room': 292, 'critical': 41, 'overflow': 32})
 C by make: [('rust-test', 8), ('builder-checks', 8), ('', 4), ('tiers', 3), ('land', 3)] codes Counter({0: 1769})
### type A (true slot waits), all lanes
  own <30 s: waits=360 wait_s=15054 (54% of bucketed) mean_wait=41.8s median_wait=17.8s own_s_total=2568 wait/own=5.86
  own 30-60 s: waits=114 wait_s=4363 (16% of bucketed) mean_wait=38.3s median_wait=20.1s own_s_total=4904 wait/own=0.89
  own 1-3 min: waits=131 wait_s=7203 (26% of bucketed) mean_wait=55.0s median_wait=28.7s own_s_total=14095 wait/own=0.51
  own 3-10 min: waits=40 wait_s=1473 (5% of bucketed) mean_wait=36.8s median_wait=16.3s own_s_total=10576 wait/own=0.14
  own >10 min: waits=0 wait_s=0 (0% of bucketed) mean_wait=0.0s median_wait=0.0s own_s_total=0 wait/own=0.00
  unbucketed (no hold end): n=19 wait_s=637
### type A, wide-kind hold (wide+overflow+room)
  own <30 s: waits=294 wait_s=12583 (52% of bucketed) mean_wait=42.8s median_wait=18.4s own_s_total=2227 wait/own=5.65
  own 30-60 s: waits=105 wait_s=4138 (17% of bucketed) mean_wait=39.4s median_wait=20.2s own_s_total=4520 wait/own=0.92
  own 1-3 min: waits=115 wait_s=6346 (26% of bucketed) mean_wait=55.2s median_wait=26.9s own_s_total=12515 wait/own=0.51
  own 3-10 min: waits=36 wait_s=1333 (5% of bucketed) mean_wait=37.0s median_wait=15.7s own_s_total=9641 wait/own=0.14
  own >10 min: waits=0 wait_s=0 (0% of bucketed) mean_wait=0.0s median_wait=0.0s own_s_total=0 wait/own=0.00
  unbucketed (no hold end): n=11 wait_s=594
### type A, small lane
  own <30 s: waits=42 wait_s=556 (55% of bucketed) mean_wait=13.2s median_wait=5.3s own_s_total=292 wait/own=1.90
  own 30-60 s: waits=6 wait_s=71 (7% of bucketed) mean_wait=11.8s median_wait=8.9s own_s_total=233 wait/own=0.30
  own 1-3 min: waits=4 wait_s=385 (38% of bucketed) mean_wait=96.3s median_wait=24.0s own_s_total=320 wait/own=1.20
  own 3-10 min: waits=0 wait_s=0 (0% of bucketed) mean_wait=0.0s median_wait=0.0s own_s_total=0 wait/own=0.00
  own >10 min: waits=0 wait_s=0 (0% of bucketed) mean_wait=0.0s median_wait=0.0s own_s_total=0 wait/own=0.00
  unbucketed (no hold end): n=5 wait_s=38
### type A, critical
  own <30 s: waits=24 wait_s=1915 (71% of bucketed) mean_wait=79.8s median_wait=88.2s own_s_total=49 wait/own=39.12
  own 30-60 s: waits=3 wait_s=154 (6% of bucketed) mean_wait=51.3s median_wait=68.0s own_s_total=152 wait/own=1.01
  own 1-3 min: waits=12 wait_s=472 (18% of bucketed) mean_wait=39.3s median_wait=33.8s own_s_total=1260 wait/own=0.37
  own 3-10 min: waits=4 wait_s=140 (5% of bucketed) mean_wait=35.0s median_wait=32.1s own_s_total=935 wait/own=0.15
  own >10 min: waits=0 wait_s=0 (0% of bucketed) mean_wait=0.0s median_wait=0.0s own_s_total=0 wait/own=0.00
  unbucketed (no hold end): n=3 wait_s=6
### type B (token-pool wait after take), by hold own duration
  own <30 s: waits=680 wait_s=4401 (30% of bucketed) mean_wait=6.5s median_wait=2.0s own_s_total=6445 wait/own=0.68
  own 30-60 s: waits=183 wait_s=3628 (25% of bucketed) mean_wait=19.8s median_wait=16.5s own_s_total=7867 wait/own=0.46
  own 1-3 min: waits=133 wait_s=5776 (39% of bucketed) mean_wait=43.4s median_wait=20.0s own_s_total=13905 wait/own=0.42
  own 3-10 min: waits=24 wait_s=900 (6% of bucketed) mean_wait=37.5s median_wait=18.1s own_s_total=5410 wait/own=0.17
  own >10 min: waits=0 wait_s=0 (0% of bucketed) mean_wait=0.0s median_wait=0.0s own_s_total=0 wait/own=0.00
  unbucketed (no hold end): n=53 wait_s=2006


Sections 4, 6 and 7, the replay and the closing lines: `results-1505Z-part-2.md`.
