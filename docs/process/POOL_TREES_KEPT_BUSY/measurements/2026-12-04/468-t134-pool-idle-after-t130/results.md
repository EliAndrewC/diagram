# 468 T130's after-figure: the coordinating session's Stop blocks once pool-idle's standing covers a freed tree (468 T134)

Load this file when: weighing 468 T130 (pool-idle's standing over a freed tree with the same next picks), or measuring the
coordinating session's Stop blocks again.

Method: the 468 T115 script, run in place and unchanged (`dev/measurements/2026-12-03/468-t115-hook-cost-after/measure.py`, read
only; its method and its one-block-per-entry count are that record's `results.md`), over the coordinating session's transcript
(`c6fd72d1-...jsonl`, the `-diagram` project; last entry 2026-12-04T05:20Z). Then each Stop blocking entry read beside the session's
next tool calls and its escape lines (`POOL_IDLE_OK`, `SCHED_OK`, `LANE_WAIT_OK`, `HANDOVER_OK` at a line's start in its text), a
one-off read of the same transcript. Run 2026-12-04 by 468 T134's builder.

Windows: 468 T130 reached main in the push of 2026-12-03 13:12Z. 13:12Z to 15:40Z is a RUN (the GM's round two and the rest, owed
#144); 15:40Z the run's stop rule fired and the run STOPPED until the GM released the held work at about 04:20Z on 2026-12-04
(468#1). Blocks in the stopped window are 468 T140's case (no pool pause), not T130's, and are listed apart. 468 T131 and T132
(finished-run off the Stop) landed in lane-139 at about 14:02Z, inside the run window.

```
window 2026-12-03T13:12Z to 2026-12-03T15:40Z  (AFTER T130: the run, 2 h 28 min; hook output seen 13:14Z to 15:39Z)
| output | firings | bytes | bytes a firing | Stop blocks carrying it |
|---|---:|---:|---:|---:|
| owed | 30 | 1,136 | 37 | 0 |
| pool-idle | 11 | 5,036 | 457 | 11 |
| clone-sync other | 1 | 180 | 180 | 0 |
| lane | 6 | 650 | 108 | 0 |
| wake notice | 5 | 819 | 163 | 0 |
| other | 2 | 498 | 249 | 0 |
| all | 55 | 8,319 | | |
blocked turns (one per Stop blocking entry): 11, 5,025 bytes
  11 carrying pool-idle

window 2026-12-03T13:12Z to 2026-12-03T16:12Z  (the task line's literal 3 h; 32 min of it the stopped run)
| pool-idle | 17 | 7,755 | 456 | 16 |
| all | 69 | 11,668 | | |
blocked turns: 16, 7,739 bytes (16 carrying pool-idle)

window 2026-12-03T15:40Z to 2026-12-03T18:40Z  (STOPPED: T140's case; hook output seen 15:48Z to 16:16Z)
| pool-idle | 6 | 2,719 | 453 | 5 |
| all | 17 | 3,681 | | |
blocked turns: 5, 2,714 bytes (5 carrying pool-idle)

window 2026-12-03T15:40Z to 2026-12-04T23:59Z  (stopped to ~04:20Z, then released; to the transcript's end, 05:20Z)
| pool-idle | 8 | 3,683 | 460 | 7 |
| all | 43 | 7,172 | | |
blocked turns: 7, 3,676 bytes (7 carrying pool-idle)
```

Activity in the run window, for scale: 30 UserPromptSubmit, 11 Stop blocks, 3 Stops cancelled; a Stop that passes now leaves no
hook entry in the transcript (finished-run's text off the Stop, 468 T131/T132), so passed stops are not counted and the share of
stops blocked is not comparable to T115's; blocks a UserPromptSubmit stand in for it.

Against T115's figures (its `results.md`):

| window | blocks | hours | blocks an hour | blocks a prompt | blocked bytes | blocked bytes an hour | pool-idle bytes an hour |
|---|---:|---:|---:|---:|---:|---:|---:|
| before T107 (02:20Z-05:20Z) | 11 | 3.00 | 3.7 | 0.23 | 9,178 | 3,059 | 2,280 |
| T107, before T130 (10:58Z-13:20Z) | 12 | 2.37 | 5.1 | 0.40 | 8,131 | 3,435 | 2,437 |
| T130, the run (13:12Z-15:40Z) | 11 | 2.47 | 4.5 | 0.37 | 5,025 | 2,037 | 2,041 |

The 11 run-window blocks, each read with the session's answer:

| at (Z) | the block names | the session's answer | kind |
|---|---|---|---|
| 13:42:17 | b4 free, 463 T032 | held 463 (the GM's migration chain, out of the run) and handed out 464 T178 | new decision |
| 13:42:55 | b2 free, 468 T134 | handed out 473 T09 on `SCHED_OK` (T134's window too short) | new decision |
| 13:46:50 | b4 free, 468 T135 | handed out 468 T135 | new decision |
| 13:59:55 | b3 free, 468 T125 | held the rest of the run (9 tasks) until round two's verdict | new decision (a hold) |
| 14:03:09 | hand-in 468 T116 waiting, no lane-wait | started lane-wait | new decision |
| 14:19:41 | b2 free, 470 T87 (newly filed) | held 470 T87 | a new filing, held |
| 15:14:49 | b1 free, 468 T137 | handed out 468 T137 | new decision |
| 15:15:17 | b2 free, 470 T88 (newly filed) | held 470 T88 | a new filing, held |
| 15:20:12 | b1 free, 470 T86 (newly filed) | held 470 T86 | a new filing, held |
| 15:25:25 | b3 free, 470 T89 (newly filed) | held 470 T89 and handed out 472 T25 | a new filing, held |
| 15:26:04 | b4 free, 472 T35 | handed out 472 T35 | new decision |

The stopped window's 5 (to 16:16Z): 15:49:58 lane-wait and handover-at (answered `LANE_WAIT_OK`, `HANDOVER_OK`); 15:57:42 and
15:58:34 the lane repair r198 (the first answered `SCHED_OK`, the runner owns it; the second after 472 T38 was held between them:
468 T141's case, a repair the lane's runner owns, on develop since f99ac02533); 15:57:59 472 T38 and 15:59:09 472 T39, new
filings held (468 T140's case). After the release, 04:43Z (468 T145) and 05:19Z (470 T92) are new picks.

Reading:

- T130's case did not occur: of the 11 run-window blocks, NONE re-held a pick the session had passed over (T115's after window: 5
  of 12). No pick was named twice in the window, and the session gave no `POOL_IDLE_OK` in it at all: it answered a pick it would
  not work with `make pool-hold` (6 blocks), handed the pick or another out (6; two blocks did both) or started the lane-wait (1),
  the route T130's own doc
  names as better than a standing escape. So T130's comparison had no occasion to fire, and this window cannot show it working,
  only that its case is gone; its unit tests (`pool_idle_hooks/tests/standing.rs`) remain its evidence.
- Blocked turns: 4.5 an hour, between T115's before (3.7) and after (5.1). Blocked bytes an hour fell 41% from T115's after (3,435
  to 2,037) and 33% from before (3,059): finished-run no longer rides a block (468 T131/T132, landed ~14:02Z), so a block is
  pool-idle's text alone, 457 bytes.
- What is left: 4 of the 11 run blocks were a task newly filed during the run and held at once (470 T86-T89): one forced turn per
  filing, while the run's own rule held every follow-up. The stopped window's 2 such blocks (472 T38, T39) are the same shape. Both
  are 468 T140's lever only while the pool is paused (its pause, 3fd604d215 on staging, also stops handouts), so the run's 4
  are not: **filed** as 468 T146 (filings held as filed while handouts run, about 1.6 forced turns an hour in this run). The
  lane-repair repeat is 468 T141's.
