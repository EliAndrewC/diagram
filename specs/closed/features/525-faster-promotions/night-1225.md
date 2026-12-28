# Promotion (check tier), 1:00 to 7:00 AM ET, 2026-12-25

All minutes. Times ET (UTC-5). Percentiles are linear interpolation. Window rule: a batch counts by its snapshot time, a task by its arrival on staging.
Scripts (read-only): /tmp/promo1225/{m,run,t,e}.py.

## Headline
| | 12-25 whole | 12-25 4:12-7:00 | 12-24 whole | 12-24 4:12-7:00 |
|---|---|---|---|---|
| batches: green / red / cut off | 26 / 4 / 2 | 25 / 1 / 0 | 29 / 6 / 0 | 24 / 1 / 0 |
| green batch, median (mean) | 3.4 (5.4) | 3.2 (4.3) | 4.8 (6.2) | 3.4 (5.0) |
| task, staging to develop, median (mean) | 38.9 (47.4) | 11.5 (12.9) | 24.5 (33.0) | 11.1 (11.9) |
| same, stall clock removed | 2.1 (7.5) | 9.3 (11.6) | no stall | no stall |

## 1. Batches
Method: lane.jsonl snapshot, run, moved/promoted rows. Green = snapshot to the moved row (or the develop reflog entry that holds the snapshot). COMPILED = the files changed from merge-base(develop, snapshot) to the snapshot include .rs .sh .py .js .toml .lock, a Makefile, or a non-.md file under rust/, scripts/ or tests/. All else is DOCS (3 of the 4 DOCS batches on 12-25 hold some non-.md file).
check-3921 (snapshot 12:47 AM, in work until 1:06, moved by hand 1:08) is outside the counts.

| green, snapshot to develop moved | n | mean | p10 | p50 | p90 | max |
|---|---|---|---|---|---|---|
| 12-25 all | 26 | 5.4 | 0.8 | 3.4 | 10.0 | 33.0 |
| 12-25 compiled | 22 | 6.3 | 1.6 | 4.0 | 10.4 | 33.0 |
| 12-25 docs | 4 | 0.6 | 0.3 | 0.5 | 0.9 | 1.1 |
| 4:12-7 all | 25 | 4.3 | 0.8 | 3.2 | 9.5 | 17.0 |
| 4:12-7 compiled | 21 | 5.0 | 1.6 | 3.7 | 9.6 | 17.0 |
| 4:12-7 docs | 4 | 0.6 | 0.3 | 0.5 | 0.9 | 1.1 |

All reds on both days were COMPILED (no DOCS batch went red).

| red batches, 12-25 | n | mean | p10 | p50 | p90 |
|---|---|---|---|---|---|
| first run (run row "minutes") | 4 | 18.8 | 9.7 | 14.9 | 30.9 |
| snapshot to end of the search for the culprit | 4 | 35.0 | 13.6 | 28.7 | 61.4 |
| red to next move of develop, any (filings included) | 4 | 4.7 | 1.7 | 4.3 | 8.0 |
| red to next promotion or hand move | 4 | 13.7 | 3.1 | 8.3 | 28.7 |
| 4:12-7 (check-3953 alone): first run / with search / any move / promotion | 1 | 13.1 / 34.3 / 2.0 / 9.8 | - | - | - |

"Any move" says little: filings move develop directly all through a red. Search end = lane-stop, or for 3953 the eject at 7:03.

| changes per batch (snapshot's commit list, merges and filings included) | n | mean | p10 | p50 | p90 | max |
|---|---|---|---|---|---|---|
| 12-25 all | 32 | 20.5 | 1.0 | 3.0 | 48.6 | 151 |
| 12-25 compiled | 28 | 23.1 | 1.0 | 6.5 | 61.0 | 151 |
| 12-25 docs | 4 | 2.0 | 1.3 | 2.0 | 2.7 | 3 |
| 12-25 green | 26 | 10.6 | 1.0 | 2.5 | 27.5 | 89 |
| 4:12-7 all | 26 | 10.0 | 1.0 | 2.5 | 24.0 | 89 |
| 4:12-7 compiled | 22 | 11.5 | 1.0 | 3.0 | 27.2 | 89 |
| 4:12-7 docs | 4 | 2.0 | 1.3 | 2.0 | 2.7 | 3 |

## 2. Where a batch's minutes go
Method: run row (setup_minutes, per-check minutes) plus the build / test / slot-wait / tool-build Phase rows of .worktrees/check in l7r-events. Each instant goes to the step open then. Green = snapshot to develop moved; red = snapshot to the first run's end. Cut-off batches and searches are not in this table.

| part (minutes, share) | 12-25 green | 12-25 red | 12-25 all | 4:12-7 all | 12-24 all |
|---|---|---|---|---|---|
| set-up | 2.4, 2% | 0.6, 1% | 2.9, 1% | 2.2, 2% | 1.7, 1% |
| compiling only | 97.2, 68% | 59.2, 79% | 156.4, 72% | 81.6, 67% | 123.9, 50% |
| compiling and testing at once | 9.0, 6% | 3.9, 5% | 12.9, 6% | 7.1, 6% | 31.3, 13% |
| testing only | 9.2, 6% | 3.2, 4% | 12.4, 6% | 8.1, 7% | 31.1, 13% |
| other checks (non-Rust) | 0.8, 1% | 0.1, 0% | 0.9, 0% | 0.8, 1% | 0.9, 0% |
| waiting for a compile place | 3.8, 3% | 3.2, 4% | 7.0, 3% | 5.2, 4% | 7.0, 3% |
| waiting for a tool build | 0 | 0 | 0 | 0 | 19.3, 8% |
| inside the Rust check, no step logged | 18.9, 13% | 4.9, 7% | 23.8, 11% | 16.5, 13% | 30.3, 12% |
| moving develop after the run | 1.4, 1% | 0 | 1.4, 1% | 1.1, 1% | 1.4, 1% |
| total | 142.8 | 75.0 | 217.8 | 122.6 | 247.0 |

- Green DOCS batches (2.5 min in all): 83% is "no step logged".
- Cut-off batches: 3924 ran 11.7 min (compile 9.0, test 0.4, both 0.4, waiting 0.1, no step 1.9); 3927 ran 9.1 (compile 3.6, test 0.1, waiting 1.5, no step 3.9).
- Not measured: the split of the 62.3 search minutes; what the "no step" time is; how much lock waits slowed a batch. The runner logged 16 lock waits on 12-25 (74.7 min union, 10 of them and 34.1 min after 4:12). Their rows do not say whether the batch stood still.

## 3. Staging to develop, per finished task's hand-in commit
Method: non-merge commits brought by each staging reflog move; arrival on develop = first develop reflog entry that holds the commit. A task commit ticks a box under specs/ or has a task id at the head of its subject (208 on 12-25: 73 by name only, 6 by tick only, so the rule is my judgment). Left out: merges, filings, "T## closed: built in", "withdrawn", "waits on". One ejected commit (1d7cc91853, 527 T09) is left out; none is otherwise still waiting. Compiled = that hand-in's files, by the rule of section 1.

| | n | mean | p10 | p50 | p90 | max |
|---|---|---|---|---|---|---|
| 12-25 all | 207 | 47.4 | 7.2 | 38.9 | 98.4 | 131.0 |
| 12-25 compiled | 142 | 55.3 | 8.4 | 51.9 | 100.6 | 128.8 |
| 12-25 docs | 65 | 30.3 | 5.5 | 14.8 | 82.1 | 131.0 |
| 12-25 all, stall removed | 207 | 7.5 | 0.0 | 2.1 | 20.0 | 58.3 |
| 12-25 compiled, stall removed | 142 | 7.8 | 0.0 | 0.0 | 28.2 | 58.3 |
| 12-25 docs, stall removed | 65 | 7.0 | 0.0 | 7.7 | 13.5 | 35.6 |
| 4:12-7 all | 81 | 12.9 | 3.5 | 11.5 | 21.6 | 58.3 |
| 4:12-7 compiled | 40 | 14.9 | 2.5 | 10.4 | 29.1 | 58.3 |
| 4:12-7 docs | 41 | 11.0 | 3.8 | 12.0 | 16.1 | 23.8 |
| 4:12-7 all, stall removed | 81 | 11.6 | 3.5 | 9.3 | 18.1 | 58.3 |
| 4:12-7 compiled, stall removed | 40 | 13.6 | 2.5 | 9.3 | 29.1 | 58.3 |
| 4:12-7 docs, stall removed | 41 | 9.6 | 3.8 | 9.3 | 13.6 | 18.2 |

- "Stall removed" subtracts from each wait its overlap with 1:43:08-4:29:51. It is arithmetic, not a forecast: it gives 0 to a task that came and went inside the stall (hence the 0 percentiles).
- The other way, keeping only tasks whose wait never touched the stall: whole n 72, mean 15.1, p10 3.3, p50 11.1, p90 37.7 (135 touched it); compiled n 40, 18.8 / 2.5 / 11.5 / 41.8; docs n 32, 10.5 / 3.5 / 10.4 / 16.0. 4:12-7: n 64, 12.2 / 3.0 / 8.9 / 19.4 (compiled n 33, 14.5 / 2.2 / 8.8 / 32.3; docs n 31, 9.7 / 3.5 / 9.9 / 15.5).

## 4. How the six hours were spent
Method: union of batch intervals (snapshot to run end or develop moved), then the search after a red (to lane-stop or the last row), then cut-off batches; the rest is idle. "Work waiting" = a finished-task commit on staging and not on develop.

| minutes | 12-25 whole (360) | 1:00-4:12 (192) | 4:12-7:00 (168) | 12-24 whole (360) | 12-24 4:12-7 (168) |
|---|---|---|---|---|---|
| batch in test | 223.1 | 101.2 | 121.9 | 245.1 | 139.3 |
| red being searched | 62.3 | 44.2 | 18.1 | 82.5 | 6.3 |
| cut-off batches (3924, 3927) | 20.8 | 20.8 | 0 | 0 | 0 |
| idle, work waiting | 49.2 | 25.8 | 23.4 | 25.5 | 15.9 |
| idle, nothing waiting | 4.6 | 0 | 4.6 | 7.0 | 6.5 |

Why idle with work waiting:
- Before 4:12: five gaps after `make lane-stop NOW=1` restarts (1:07-1:10, 2:59:45-3:03:48, 3:15:31-3:17:45, 3:27:20-3:32:55, 3:55:53-4:02:04), then 1:43-1:46 and a short one at 4:11. The restart row comes within seconds; what filled the minutes up to the next snapshot is not recorded.
- After 4:12: only turnarounds of 0.1 to 2.8 min between one batch and the next snapshot, most with the runner restarting on a moved tool.
- Lock waits overlap 2.9 idle minutes.

The stall: confirmed. check-3922 was promoted at 1:43:08 and the next promotion was check-3928 at 4:29:51 (167 min). Hand moves in between: 3:00:18, 3:27:22 (the mend alone) and 3:56:07; the "about 3:00 and 3:56" are right. Outside it, 1:08:32 was also a hand move (check-3921).

## 5. Red batches, 12-25
Method: run, probe, attribute rows and attempts/check-*.log. Stood still = the previous promotion or hand move to the next one; also given from the red.

| id | snapshot / red | changes | failing | cause | chance or real | develop: red to next / whole standstill |
|---|---|---|---|---|---|---|
| check-3923 | 1:46 / 2:23 AM | 31 | task_brief test what_a_light_tree_is_sent_to_run_is_never_refused_there; builder-steps | new citation lines grew common.md past its row (15,862 vs 14,810 bytes); a test looks for a paragraph by its first words (per the night's notes) | real | 36.8 / 77.2 |
| check-3925 | 3:17 / 3:25 AM | 22 | the same two | develop itself red after the 3:00 hand move; the two candidates it named were not at fault | real, inherited | 1.5 / 27.1 |
| check-3926 | 3:32 / 3:49 AM | 120 | reviews test every_agent_file_carries_its_sources_as_they_are | agent files' generated copies left stale (527 T79) | real | 6.7 / 28.8 |
| check-3953 | 6:28 / 6:41 AM | 11 | guard/builders test a_cut_call_s_check_goes_on_is_followed_...; builder-steps | (a) flaky end-to-end test; (b) build-half.md names `make builder-next`, its row lacks it | (a) chance: passed on develop and on later prefixes; (b) real | 9.8 / 24.6 (a 5-change prefix moved at 6:51) |

Cut off, not red: check-3924 (3:03, 45 changes, stopped 3:15) and check-3927 (4:02, 151 changes, stopped 4:11).

## 6. Example batches (green, whole window)

| class, percentile (target) | id | snapshot | changes | minutes | where they went |
|---|---|---|---|---|---|
| compiled p10 (1.6) | check-3948 | 6:08 AM | 1 (527 T03) | 1.6 | compile 0.8, test 0.55, no step 0.24 |
| compiled p50 (4.0) | check-3937 | 5:29 AM | 6 | 4.2 | compile 3.1, wait for a place 0.4, no step 0.4, moving 0.25, test 0.07 |
| compiled p90 (10.4) | check-3952 | 6:16 AM | 2 (526 T99, 527 T05) | 10.4 | compile 9.1, compile+test 0.9, no step 0.3 |
| docs p10 (0.3) | check-3942 | 5:53 AM | 2 | 0.3 | no step 0.25 |
| docs p50 (0.5) | check-3944 | 5:56 AM | 1 | 0.4 | no step 0.35 |
| docs p90 (0.9) | check-3935 | 5:15 AM | 2 | 1.1 | no step 0.93, set-up 0.15 |

check-3943 (1.6 min) ties for compiled p10.

## 7. 12-24, same window and method
| | n | mean | p10 | p50 | p90 |
|---|---|---|---|---|---|
| green all | 29 | 6.2 | 0.6 | 4.8 | 11.9 |
| green compiled | 21 | 8.2 | 2.4 | 9.0 | 13.5 |
| green docs | 8 | 1.1 | 0.3 | 0.8 | 1.9 |
| red, first run (all compiled) | 6 | 10.7 | 8.8 | 10.3 | 13.1 |
| red to next any move | 6 | 3.8 | 0.1 | 0.2 | 11.1 |
| red to next promotion | 6 | 30.7 | 15.4 | 29.2 | 47.4 |
| changes, all / compiled / docs | 35 / 27 / 8 | 11.7 / 13.8 / 4.6 | 1.0 / 1.0 / 1.7 | 6.0 / 10.0 / 3.5 | 32.2 / 35.4 / 8.4 |
| task wait all | 71 | 33.0 | 4.9 | 24.5 | 65.8 |
| task wait compiled | 47 | 35.1 | 7.7 | 28.8 | 66.1 |
| task wait docs | 24 | 28.9 | 4.2 | 18.3 | 65.6 |
| 4:12-7 green all | 24 | 5.0 | 0.5 | 3.4 | 10.3 |
| 4:12-7 green compiled | 17 | 6.7 | 2.2 | 6.2 | 10.8 |
| 4:12-7 green docs | 7 | 0.8 | 0.3 | 0.7 | 1.6 |
| 4:12-7 red run / any move (one red) | 1 | 11.3 / 11.1 | - | - | - |
| 4:12-7 changes, all | 25 | 6.2 | 1.0 | 4.0 | 14.4 |
| 4:12-7 task wait all | 31 | 11.9 | 3.5 | 11.1 | 20.2 |
| 4:12-7 task wait compiled / docs | 19 / 12 | 12.3 / 11.3 | 3.3 / 3.9 | 13.2 / 10.7 | 20.3 / 19.8 |

- The 525 handoff gives the same green and staging-to-develop figures within rounding. Its red mean of 24.6 includes the search; its first-run part here is 10.7.
- Further 12-24 figures (mean / p10 / p50 / p90): green-batch changes (n 29) 8.6 / 1.0 / 4.0 / 19.4; 4:12-7 compiled changes (n 18) 7.4 / 1.0 / 4.5 / 16.3; 4:12-7 docs changes (n 7) 3.3 / 1.6 / 3.0 / 4.8; 4:12-7 red to next promotion (check-3815) 11.6.
