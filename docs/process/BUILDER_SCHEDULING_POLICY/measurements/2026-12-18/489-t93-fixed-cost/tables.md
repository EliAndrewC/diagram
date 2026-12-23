hand-ins by a brief (no lane repair) 614, no builder transcript left 159, measured 455; holding several tasks 9

## Minutes a task by lines landed (medians; specs, ledgers and refs left out)

| group | tasks | brief | plan | checks | file | handin | fixed | read+work | rework | all min | fixed % | turns fixed/all | M tokens fixed/all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0-50 | 64 | 0.3 | 2.5 | 1.0 | 0.0 | 1.3 | 8.7 | 2.8 | 0.0 | 12.1 | 68% | 25/47 | 2.04/3.32 |
| 51-150 | 108 | 0.3 | 3.9 | 5.4 | 0.0 | 1.3 | 13.9 | 6.5 | 0.0 | 22.6 | 64% | 26/57 | 2.90/5.31 |
| 151-300 | 90 | 0.3 | 3.9 | 7.5 | 0.0 | 1.1 | 15.4 | 9.0 | 0.0 | 26.0 | 65% | 28/68 | 3.79/7.86 |
| 301-600 | 89 | 0.3 | 5.3 | 10.7 | 0.0 | 2.3 | 22.6 | 15.0 | 0.0 | 39.1 | 58% | 30/86 | 5.08/11.15 |
| 601-up | 55 | 0.4 | 7.1 | 17.2 | 0.2 | 2.4 | 30.9 | 24.9 | 0.1 | 73.0 | 54% | 40/124 | 7.75/21.09 |
| all | 406 | 0.3 | 4.1 | 7.0 | 0.0 | 1.5 | 16.6 | 9.4 | 0.0 | 28.0 | 60% | 28/66 | 3.64/7.49 |

## By kind tag

| group | tasks | brief | plan | checks | file | handin | fixed | read+work | rework | all min | fixed % | turns fixed/all | M tokens fixed/all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| docs | 44 | 0.5 | 1.9 | 0.0 | 0.0 | 1.1 | 7.0 | 5.4 | 0.0 | 13.5 | 56% | 27/54 | 2.41/5.44 |
| local | 260 | 0.3 | 3.9 | 8.7 | 0.0 | 2.1 | 17.1 | 8.8 | 0.0 | 27.6 | 62% | 28/64 | 3.49/6.91 |
| mechanism | 71 | 0.3 | 5.1 | 10.1 | 0.0 | 1.2 | 21.9 | 14.0 | 0.0 | 38.1 | 59% | 32/82 | 4.77/10.05 |
| speed | 15 | 0.2 | 5.8 | 13.1 | 0.4 | 1.1 | 28.5 | 15.7 | 0.0 | 44.2 | 58% | 24/55 | 3.21/5.74 |
| structural | 15 | 0.3 | 6.4 | 6.5 | 0.4 | 0.9 | 20.0 | 16.5 | 0.0 | 42.0 | 51% | 39/116 | 7.75/18.53 |
| untagged | 1 | 0.2 | 0.0 | 2.7 | 0.0 | 1.2 | 4.1 | 5.3 | 0.0 | 9.4 | 44% | 5/15 | 0.93/2.11 |

## By the number of tasks in the hand-in

| group | tasks | brief | plan | checks | file | handin | fixed | read+work | rework | all min | fixed % | turns fixed/all | M tokens fixed/all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 406 | 0.3 | 4.1 | 7.0 | 0.0 | 1.5 | 16.6 | 9.4 | 0.0 | 28.0 | 60% | 28/66 | 3.64/7.49 |
| 2-3 | 8 | 0.8 | 4.2 | 21.3 | 0.0 | 1.9 | 45.3 | 16.4 | 0.2 | 59.2 | 63% | 55/102 | 7.41/12.27 |

Check commands a task: median 5; the longest one 3.5 min of 6.7 in all (medians)
Checks min by crates touched: {0: (59, 0), 1: (189, 5.8), 2: (90, 13.8), 3: (34, 16.7), 4: (19, 22.0), 5: (6, 10.3)}
size by tag local: n 260 median 180 p90 580, at most 150 lines 44%
size by tag docs: n 44 median 60 p90 288, at most 150 lines 73%
size by tag mechanism: n 71 median 315 p90 825, at most 150 lines 25%
size by tag structural: n 15 median 895 p90 2518, at most 150 lines 0%
size by tag speed: n 15 median 223 p90 705, at most 150 lines 40%
size by tag untagged: n 1 median 43 p90 43, at most 150 lines 100%

put back by the lane: one task 53 of 406 (13%); several 1 of 9 (11%); by size {'0-50': '5 of 64 (8%)', '51-150': '10 of 108 (9%)', '151-300': '13 of 90 (14%)', '301-600': '14 of 89 (16%)', '601-1000000000': '11 of 55 (20%)'}
correctness tier minutes a snapshot by its changes (6 = 6 or more): {1: (597, 1.5), 2: (270, 0.2), 3: (95, 0.4), 4: (61, 0.7), 5: (37, 4.1), 6: (143, 3.6)}

## The replay (6.4 days, 285 h of one-task builders)

| small is | joined by | at most | within h | small tasks | groups | tasks in them | saved h low-high | of all builder time | M input-token equivalents saved low-high | added by the carried context | context median / p90 k | over 300k | overlap wait ended h |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <=150 lines | crate | 2 | any | 172 | 23 | 46 | 1.3-5.0 | 0.5-1.7% | 3.9-8.1 | 8.2 | 218 / 277 | 0 of 23 | 7.1 |
| <=150 lines | crate | 3 | any | 172 | 21 | 48 | 1.6-6.4 | 0.6-2.2% | 4.4-9.4 | 11.6 | 250 / 298 | 2 of 21 | 7.5 |
| <=150 lines | crate | 3 | 4 | 172 | 14 | 32 | 1.3-4.5 | 0.5-1.6% | 2.6-6.0 | 7.3 | 245 / 298 | 2 of 14 | 7.4 |
| <=150 lines | file | 3 | any | 172 | 12 | 27 | 0.7-2.4 | 0.3-0.8% | 2.2-5.0 | 6.5 | 228 / 298 | 2 of 12 | 1.3 |
| <=300 lines | crate | 3 | any | 262 | 41 | 101 | 3.3-14.1 | 1.1-5.0% | 10.5-22.9 | 40.3 | 289 / 406 | 18 of 41 | 27.1 |
| <=50 lines | crate | 3 | any | 64 | 3 | 6 | 0.1-0.3 | 0.0-0.1% | 0.4-0.6 | 0.5 | 177 / 177 | 0 of 3 | 2.8 |
| tag local/docs | crate | 3 | any | 304 | 54 | 139 | 7.9-30.6 | 2.8-10.7% | 20.6-47.5 | 115.6 | 387 / 536 | 38 of 54 | 34.5 |
| tag local/docs | file | 3 | any | 304 | 44 | 106 | 4.4-17.3 | 1.5-6.1% | 13.8-30.7 | 73.0 | 350 / 542 | 27 of 44 | 28.3 |
| <=1000000000 lines | line | 3 | any | 141 | 6 | 14 | 0.5-2.9 | 0.2-1.0% | 1.8-3.8 | 8.4 | 348 / 487 | 3 of 6 | 3.6 |

hand-ins holding several tasks, measured:
  ['477 T436', '477 T441', '477 T442'] closing-half lines 1061 min 154 fixed 62 ctx 304k sessions 2 
  ['477 T500', '477 T510'] fix lines 521 min 80 fixed 59 ctx 232k sessions 1 
  ['486 T13', '486 T421'] fix lines 0 min 9 fixed 5 ctx 97k sessions 2 
  ['485 T51', '485 T87'] fix lines 243 min 23 fixed 19 ctx 142k sessions 1 
  ['485 T94', '485 T92'] fix lines 25 min 63 fixed 51 ctx 123k sessions 2 
  ['477 T626', '477 T625'] fix lines 781 min 102 fixed 63 ctx 262k sessions 2 put back
  ['477 T646', '477 T654'] fix lines 447 min 55 fixed 39 ctx 272k sessions 2 
  ['477 T718', '477 T720'] fix lines 110 min 115 fixed 59 ctx 236k sessions 2 
  ['489 T68', '489 T97'] fix lines 345 min 43 fixed 14 ctx 206k sessions 1 

put back to handed in again: 51 of 57 followed, median 21 min, p90 61
why put back {'refusal': 14, 'red': 30, 'revert': 13}
window: first measured builder 2026-12-12 12:45:44.799000 hand-ins lost by day {'2026-12-09': 107, '2026-12-10': 30, '2026-12-11': 5, '2026-12-12': 9, '2026-12-14': 1, '2026-12-15': 5, '2026-12-17': 1, '2026-12-18': 1}
tier minutes by the hand-ins in the snapshot (4 = 4 or more): n, median, sum {1: (460, 3.8, 2720), 2: (54, 8.0, 450), 3: (21, 12.5, 257), 4: (51, 9.6, 577)}
context at the end over 300k: 22 of 406 one-task; median 156k

The most batching could save, every fixed step of each later task saved whole:
  <=50 lines: 0.4 h (0.2%), 1.0 M token equivalents against 0.5 added; 3 hand-ins fewer, 0.3 h of the correctness tier at 5.9 min each; 1 mates put back with another, 0.3 h at the median return
  <=150 lines: 10.4 h (3.7%), 14.2 M token equivalents against 11.6 added; 27 hand-ins fewer, 2.7 h of the correctness tier at 5.9 min each; 8 mates put back with another, 2.7 h at the median return
  <=300 lines: 22.6 h (8.0%), 35.8 M token equivalents against 40.3 added; 60 hand-ins fewer, 5.9 h of the correctness tier at 5.9 min each; 20 mates put back with another, 6.8 h at the median return
All one-task builders: token equivalents 666 M; repeat check commands (all but the longest) 63 h of 101 h
the standing rule's 'small' by the task line: 141 tasks, median 168 lines landed, 47% at most 150

hand-ins since 2026-12-09 holding several tasks: 80 - the lane's own batch repairs 64, one task with absorbed ones (ALSO=) 11, briefed as a bundle 5
bundles briefed since 2026-12-09 (no lane repair): ['477 T251,T252', '477 T264,T266', '477 T275,T278', '477 T300,T301,T302', '477 T324,T325,T334']
