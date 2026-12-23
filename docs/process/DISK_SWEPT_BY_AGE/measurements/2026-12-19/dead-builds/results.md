# The build cache's dead builds, 2026-12-19 16:13Z

How got: `python3 -I map.py b1` and so on for every tree with a build cache, read-only, 12 at once at idle priority (the longest
profile 191 s so; b1's `debug` 40 s alone). `land-head` has no tree, so nothing of it was judged. Sizes are blocks on disk, decimal GB.

| figure | value |
|---|---|
| units read | 10,800 |
| dead units | 2,845, their deps/ files 27.8 GB |
| incremental directories | 6,056, 170.2 GB |
| tied to a dead unit | 2,435, 78.0 GB |
| tied to no unit | 818, 11.2 GB, left alone |
| dead units built after their tree's Cargo.lock last changed | 0 |

The last row is weak for a tree whose Cargo.lock had just changed (b1, b5) and strong for those unchanged 7 to 12 hours (b2, b6, b7,
check). No test was made that a build after the removal compiles nothing it would not have. Each profile's line:

```
b1/debug {'units': 862, 'dead': 398, 'deadGB': 2.4, 'orphanGB': 0.0, 'inc': 679, 'live': 235, 'deadinc': 290, 'un': 154, 'incGB': 14.3, 'inc_deadGB': 6.4, 'inc_unGB': 1.9, 'dead_built_after_lock': 0, 'locktime': '16:09'} owners>1 0 157s
b1/tool {'units': 271, 'dead': 59, 'deadGB': 0.5, 'orphanGB': 0.0, 'inc': 116, 'live': 57, 'deadinc': 59, 'un': 0, 'incGB': 3.8, 'inc_deadGB': 1.9, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '16:09'} owners>1 6 38s
b1/cover-guard/target/debug {'units': 36, 'dead': 1, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 1, 'live': 0, 'deadinc': 1, 'un': 0, 'incGB': 0.3, 'inc_deadGB': 0.3, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '16:09'} owners>1 0 1s
b1/cover-joined/target/debug {'units': 238, 'dead': 80, 'deadGB': 1.6, 'orphanGB': 0.0, 'inc': 80, 'live': 0, 'deadinc': 80, 'un': 0, 'incGB': 3.7, 'inc_deadGB': 3.7, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '16:09'} owners>1 0 54s
b1/491-t03-llvmcov/llvm-cov-target/debug {'units': 56, 'dead': 21, 'deadGB': 0.4, 'orphanGB': 0.0, 'inc': 21, 'live': 0, 'deadinc': 21, 'un': 0, 'incGB': 1.0, 'inc_deadGB': 1.0, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '16:09'} owners>1 0 4s
b2/debug {'units': 854, 'dead': 267, 'deadGB': 2.1, 'orphanGB': 0.0, 'inc': 617, 'live': 278, 'deadinc': 210, 'un': 129, 'incGB': 13.9, 'inc_deadGB': 5.7, 'inc_unGB': 1.6, 'dead_built_after_lock': 0, 'locktime': '05:35'} owners>1 0 191s
b2/tool {'units': 288, 'dead': 58, 'deadGB': 0.6, 'orphanGB': 0.0, 'inc': 126, 'live': 68, 'deadinc': 58, 'un': 0, 'incGB': 4.5, 'inc_deadGB': 2.1, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '05:35'} owners>1 6 61s
b2/cover-guard/target/debug {'units': 43, 'dead': 1, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 8, 'live': 7, 'deadinc': 1, 'un': 0, 'incGB': 0.9, 'inc_deadGB': 0.3, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '05:35'} owners>1 0 2s
b2/cover-joined/target/debug {'units': 124, 'dead': 53, 'deadGB': 1.1, 'orphanGB': 0.0, 'inc': 86, 'live': 33, 'deadinc': 53, 'un': 0, 'incGB': 3.7, 'inc_deadGB': 2.3, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '05:35'} owners>1 0 8s
b3/debug {'units': 790, 'dead': 267, 'deadGB': 2.1, 'orphanGB': 0.0, 'inc': 552, 'live': 235, 'deadinc': 210, 'un': 107, 'incGB': 13.0, 'inc_deadGB': 5.7, 'inc_unGB': 1.3, 'dead_built_after_lock': 0, 'locktime': '09:56'} owners>1 0 180s
b3/tool {'units': 142, 'dead': 49, 'deadGB': 0.4, 'orphanGB': 0.0, 'inc': 104, 'live': 55, 'deadinc': 49, 'un': 0, 'incGB': 3.5, 'inc_deadGB': 1.6, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '09:56'} owners>1 5 37s
b3/cover-guard/target/debug {'units': 36, 'dead': 1, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 1, 'live': 0, 'deadinc': 1, 'un': 0, 'incGB': 0.3, 'inc_deadGB': 0.3, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '09:56'} owners>1 0 4s
b3/cover-joined/target/debug {'units': 183, 'dead': 28, 'deadGB': 0.6, 'orphanGB': 0.0, 'inc': 28, 'live': 0, 'deadinc': 28, 'un': 0, 'incGB': 1.6, 'inc_deadGB': 1.6, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '09:56'} owners>1 0 29s
b4/debug {'units': 310, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 113, 'live': 106, 'deadinc': 0, 'un': 7, 'incGB': 2.8, 'inc_deadGB': 0, 'inc_unGB': 0.2, 'dead_built_after_lock': 0, 'locktime': '14:27'} owners>1 0 7s
b4/tool {'units': 230, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 68, 'live': 68, 'deadinc': 0, 'un': 0, 'incGB': 2.3, 'inc_deadGB': 0, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '14:27'} owners>1 3 16s
b4/cover-guard/target/debug {'units': 39, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 4, 'live': 4, 'deadinc': 0, 'un': 0, 'incGB': 0.1, 'inc_deadGB': 0, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '14:27'} owners>1 0 2s
b4/cover-joined/target/debug {'units': 68, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 33, 'live': 33, 'deadinc': 0, 'un': 0, 'incGB': 1.6, 'inc_deadGB': 0, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '14:27'} owners>1 0 17s
b5/debug {'units': 774, 'dead': 223, 'deadGB': 1.5, 'orphanGB': 0.0, 'inc': 532, 'live': 249, 'deadinc': 177, 'un': 106, 'incGB': 12.7, 'inc_deadGB': 4.9, 'inc_unGB': 1.3, 'dead_built_after_lock': 0, 'locktime': '16:00'} owners>1 0 162s
b5/tool {'units': 274, 'dead': 55, 'deadGB': 0.4, 'orphanGB': 0.0, 'inc': 112, 'live': 57, 'deadinc': 55, 'un': 0, 'incGB': 3.8, 'inc_deadGB': 1.8, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '16:00'} owners>1 6 32s
b5/cover-guard/target/debug {'units': 35, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 0, 'live': 0, 'deadinc': 0, 'un': 0, 'incGB': 0, 'inc_deadGB': 0, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '16:00'} owners>1 0 0s
b5/cover-joined/target/debug {'units': 75, 'dead': 37, 'deadGB': 0.7, 'orphanGB': 0.0, 'inc': 37, 'live': 0, 'deadinc': 37, 'un': 0, 'incGB': 1.9, 'inc_deadGB': 1.9, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '16:00'} owners>1 0 13s
b6/debug {'units': 743, 'dead': 185, 'deadGB': 1.5, 'orphanGB': 0.0, 'inc': 505, 'live': 269, 'deadinc': 162, 'un': 74, 'incGB': 11.5, 'inc_deadGB': 4.1, 'inc_unGB': 1.0, 'dead_built_after_lock': 0, 'locktime': '03:51'} owners>1 0 161s
b6/tool {'units': 279, 'dead': 49, 'deadGB': 0.4, 'orphanGB': 0.0, 'inc': 117, 'live': 68, 'deadinc': 49, 'un': 0, 'incGB': 4.0, 'inc_deadGB': 1.6, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '03:51'} owners>1 6 34s
b6/cover-guard/target/debug {'units': 43, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 8, 'live': 8, 'deadinc': 0, 'un': 0, 'incGB': 0.5, 'inc_deadGB': 0, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '03:51'} owners>1 0 9s
b6/cover-joined/target/debug {'units': 121, 'dead': 53, 'deadGB': 1.0, 'orphanGB': 0.0, 'inc': 83, 'live': 30, 'deadinc': 53, 'un': 0, 'incGB': 3.4, 'inc_deadGB': 2.3, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '03:51'} owners>1 0 41s
b7/debug {'units': 787, 'dead': 256, 'deadGB': 1.8, 'orphanGB': 0.0, 'inc': 551, 'live': 238, 'deadinc': 202, 'un': 111, 'incGB': 12.5, 'inc_deadGB': 5.1, 'inc_unGB': 1.4, 'dead_built_after_lock': 0, 'locktime': '05:12'} owners>1 0 167s
b7/tool {'units': 272, 'dead': 53, 'deadGB': 0.4, 'orphanGB': 0.0, 'inc': 110, 'live': 57, 'deadinc': 53, 'un': 0, 'incGB': 3.6, 'inc_deadGB': 1.7, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '05:12'} owners>1 5 43s
b7/cover-guard/target/debug {'units': 36, 'dead': 1, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 1, 'live': 0, 'deadinc': 1, 'un': 0, 'incGB': 0.3, 'inc_deadGB': 0.3, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '05:12'} owners>1 0 2s
b7/cover-joined/target/debug {'units': 76, 'dead': 41, 'deadGB': 0.9, 'orphanGB': 0.0, 'inc': 39, 'live': 0, 'deadinc': 39, 'un': 0, 'incGB': 1.7, 'inc_deadGB': 1.7, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '05:12'} owners>1 0 35s
check/debug {'units': 434, 'dead': 131, 'deadGB': 2.0, 'orphanGB': 0.0, 'inc': 276, 'live': 145, 'deadinc': 131, 'un': 0, 'incGB': 10.1, 'inc_deadGB': 4.9, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '03:40'} owners>1 0 133s
check/tool {'units': 400, 'dead': 55, 'deadGB': 0.4, 'orphanGB': 0.0, 'inc': 125, 'live': 70, 'deadinc': 55, 'un': 0, 'incGB': 4.2, 'inc_deadGB': 1.8, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '03:40'} owners>1 8 65s
coordinator/tool {'units': 132, 'dead': 43, 'deadGB': 0.3, 'orphanGB': 0.0, 'inc': 94, 'live': 51, 'deadinc': 43, 'un': 0, 'incGB': 3.2, 'inc_deadGB': 1.4, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '03:41'} owners>1 4 7s
land-head/debug {'units': 71, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 36, 'live': 30, 'deadinc': 0, 'un': 6, 'incGB': 0.7, 'inc_deadGB': 0, 'inc_unGB': 0.4, 'dead_built_after_lock': 0, 'locktime': 'NO TREE'} owners>1 0 2s
land-head/tool {'units': 73, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 35, 'live': 35, 'deadinc': 0, 'un': 0, 'incGB': 1.2, 'inc_deadGB': 0, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': 'NO TREE'} owners>1 1 2s
land/debug {'units': 621, 'dead': 155, 'deadGB': 0.1, 'orphanGB': 0.0, 'inc': 330, 'live': 115, 'deadinc': 92, 'un': 123, 'incGB': 4.7, 'inc_deadGB': 1.1, 'inc_unGB': 1.9, 'dead_built_after_lock': 0, 'locktime': '09:15'} owners>1 0 23s
land/release {'units': 2, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 0, 'live': 0, 'deadinc': 0, 'un': 0, 'incGB': 0, 'inc_deadGB': 0, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '09:15'} owners>1 0 0s
land/tool {'units': 402, 'dead': 55, 'deadGB': 0.4, 'orphanGB': 0.0, 'inc': 127, 'live': 72, 'deadinc': 55, 'un': 0, 'incGB': 4.2, 'inc_deadGB': 1.8, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '09:15'} owners>1 8 100s
land/cover-guard/target/debug {'units': 47, 'dead': 1, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 12, 'live': 11, 'deadinc': 1, 'un': 0, 'incGB': 1.3, 'inc_deadGB': 0.4, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '09:15'} owners>1 0 6s
land/cover-joined/target/debug {'units': 532, 'dead': 169, 'deadGB': 4.2, 'orphanGB': 0.0, 'inc': 288, 'live': 118, 'deadinc': 169, 'un': 1, 'incGB': 13.3, 'inc_deadGB': 8.3, 'inc_unGB': 0.2, 'dead_built_after_lock': 0, 'locktime': '09:15'} owners>1 0 134s
land/cover-phases/target/debug {'units': 1, 'dead': 0, 'deadGB': 0.0, 'orphanGB': 0.0, 'inc': 1, 'live': 1, 'deadinc': 0, 'un': 0, 'incGB': 0.1, 'inc_deadGB': 0, 'inc_unGB': 0, 'dead_built_after_lock': 0, 'locktime': '09:15'} owners>1 0 1s
```

## The built rule on the same cache, 2026-12-20 00:38Z

How got: `l7r-guard --scratch-sweep dead-dry` (`sweep/dead.rs`, 494 T97's tree b3) at idle priority, load 13 to 15, nothing removed;
then `map.py b2 b7 b3`. Between the two days' readings most of the dead builds had gone; by what was not looked into.

| figure | value |
|---|---|
| dead over every judged tree | 5.8 GB in 17 profiles |
| the whole run | 43 s |
| b3, `debug` and `tool` | 519.2 and 206.8 MB; `map.py` the same day 0.6 and 0.2 GB |
| b3's `tool`, copied and swept | 279 units to 271; `map.py` calls 8 dead there |
| the guard built in that swept copy | 4 units compiled: `l7r_guard_run_state`, edited since, and the 3 built on it; none the sweep took |
