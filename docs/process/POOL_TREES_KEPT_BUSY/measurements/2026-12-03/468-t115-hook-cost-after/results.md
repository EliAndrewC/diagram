# 468 T107's hook output before and after: the coordinating session's per-turn hook cost (468 T115, T120)

Load this file when: weighing 468 T107's hook changes (said once until it changes) or 468 T130's standing pick, or measuring the
coordinating session's hook output again.

Method: `measure.py` (read only) over the coordinating session's transcript (`c6fd72d1-...jsonl`, the `-diagram` project): every
hook output shown to the model - a Stop or UserPromptSubmit hook's text, a PreToolUse hook's added context, a Stop hook's block -
split into each guard's text by its opening words, its bytes the UTF-8 of that text. A BLOCKED TURN is one Stop blocking entry
(`hook_blocking_error`), counted once whatever guards ride in it; each guard's last column is the blocks that carry its text.
This corrects lane-125's first copy of the script (the fix-up cf33350b47, which never landed), whose column gave each riding guard a
block and summed to 189 blocks where the transcript held 77 (lane-126 review f185, 468 T120). Its firings and bytes are unchanged.
`owed` now also matches 468 T106's one-line form (`owed: N open, none due`); the before windows hold none of it.

Run 2026-12-03 13:20Z. T107 reached main in the push of 10:58Z (`f7863d5b65`, the first main tip carrying `8bbd37bbc1`); 468 T129
(lane-wait wakes only on a line that owes an action) in the push of 12:41Z, 468 T130 (pool-idle's standing over a freed tree with
the same next picks) in the push of 13:12Z. So the after window is T107's alone to 12:41Z and holds T130 for its last 3 minutes.
468 T131 and T132 (finished-run, owed at Stop) are not on main.

```
window 2026-12-03T02:20Z to 2026-12-03T05:20Z  (BEFORE: T107's 3 h)
| output | firings | bytes | bytes a firing | Stop blocks carrying it |
|---|---:|---:|---:|---:|
| owed | 47 | 58,642 | 1,247 | 0 |
| pool-idle | 12 | 6,841 | 570 | 11 |
| clone-sync mid-task | 5 | 624 | 124 | 0 |
| clone-sync other | 4 | 612 | 153 | 0 |
| lane | 1 | 339 | 339 | 0 |
| wake notice | 50 | 8,465 | 169 | 0 |
| finished-run | 32 | 7,537 | 235 | 10 |
| other | 2 | 261 | 130 | 0 |
| all | 153 | 83,321 | | |
blocked turns (one per Stop blocking entry): 11, 9,178 bytes
  10 carrying finished-run + pool-idle
  1 carrying pool-idle

window 2026-12-02T12:35Z to 2026-12-03T05:20Z  (BEFORE: the code comments' long window)
| owed | 390 | 392,704 | 1,006 | 0 |
| pool-idle | 96 | 48,955 | 509 | 77 |
| clone-sync mid-task | 16 | 1,930 | 120 | 0 |
| clone-sync other | 15 | 2,291 | 152 | 0 |
| lane | 33 | 13,663 | 414 | 0 |
| wake notice | 165 | 27,264 | 165 | 0 |
| finished-run | 377 | 89,179 | 236 | 68 |
| other | 23 | 4,617 | 200 | 0 |
| all | 1115 | 580,603 | | |
blocked turns: 77, 70,911 bytes (68 carrying finished-run + pool-idle, 9 pool-idle alone)

window 2026-12-03T10:58Z to 2026-12-03T13:20Z  (AFTER: T107 on main; 2 h 22 min, hook output seen to 13:15Z)
| output | firings | bytes | bytes a firing | Stop blocks carrying it |
|---|---:|---:|---:|---:|
| owed | 30 | 1,112 | 37 | 0 |
| pool-idle | 12 | 5,768 | 480 | 12 |
| wake notice | 5 | 830 | 166 | 0 |
| finished-run | 34 | 8,087 | 237 | 9 |
| other | 2 | 498 | 249 | 0 |
| all | 83 | 16,295 | | |
blocked turns: 12, 8,131 bytes (9 carrying finished-run + pool-idle, 3 pool-idle alone)

window 2026-12-03T10:20Z to 2026-12-03T13:20Z  (the literal last 3 h; 38 min before T107 reached main)
| owed | 33 | 1,223 | 37 | 0 |
| pool-idle | 13 | 6,254 | 481 | 13 |
| wake notice | 6 | 999 | 166 | 0 |
| finished-run | 39 | 9,285 | 238 | 10 |
| other | 2 | 498 | 249 | 0 |
| all | 93 | 18,259 | | |
blocked turns: 13, 8,850 bytes (10 carrying finished-run + pool-idle, 3 pool-idle alone)
```

Activity in each 3 h-scale window, for scale: before 47 UserPromptSubmit, 42 Stop (21 passed, 11 blocked, 10 cancelled); after 30
UserPromptSubmit, 33 Stop (21 passed, 12 blocked).

T107's four outputs, before (3 h) against after (2 h 22 min):

| output | before firings | before bytes | after firings | after bytes | after bytes an hour, before's |
|---|---:|---:|---:|---:|---:|
| clone-sync mid-task | 5 | 624 | 0 | 0 | 0 / 208 |
| lane hold line | 1 | 339 | 0 | 0 | 0 / 113 |
| wake notice | 50 | 8,465 | 5 | 830 | 351 / 2,822 |
| pool-idle | 12 | 6,841 | 12 | 5,768 | 2,437 / 2,280 |
| the four | 68 | 16,269 | 17 | 6,598 | 2,788 / 5,423 |
| blocked turns (all Stop blocks) | 11 | 9,178 | 12 | 8,131 | 5.1 / 3.7 an hour |

Reading:

- Said once works where it reached: clone-sync's mid-task notice and the lane hold line said nothing in the after window, the
  wake notice fell from 50 firings to 5 (90%), and T107's four outputs together from 5,423 to 2,788 bytes an hour (49% less).
- The blocked turns did NOT fall: 12 in 2 h 22 min against 11 in 3 h (36% of stops blocked against 26%). Every block carries
  pool-idle; finished-run never blocks alone (in all four windows its text rides a pool-idle block), so the blocks are pool-idle's.
- The 12 after blocks, read against the pool log (`builder-pool.log`) and the session's answer to each: 6 are a new decision (468
  T127 offered 11:01Z and handed out; the lane arm's hand-in with no lane-wait 11:22Z, started; 463 T032 first offered 12:03Z; the
  r187 and r188 repairs 12:16Z and 12:55Z; 468 T115 on a newly freed b2 12:58Z). 5 name the same pick the session had passed over
  by `POOL_IDLE_OK` the stop before, re-held because a tree was freed since (468 T108 at 11:11Z, b2 freed 11:10:22Z; 463 T032 at
  12:16:09Z, 12:25Z, 12:32Z and 12:56Z, after b2 12:14Z, b1 12:23Z, b2 12:30Z and b1 12:54Z were freed) - the case 468 T130 was
  built for, which reached main only at 13:12Z. 1 is the lane arm said again (11:51Z, the same text as 11:22Z: the lane-wait the
  session started at 11:22Z had ended with the hand-in still waiting). No block in the window repeated a pick over no tree freed
  since, so T107's standing escape held where it applies.
- `owed` (T106's, its after-figure 468 T116's): 47 firings and 58,642 bytes to 30 and 1,112 - shown here only because the script
  splits it out.
- What is left: pool-idle's blocks under T130 are not yet measurable (3 minutes of the window); finished-run's 237 bytes a firing
  at Stop are 468 T131's (not on main).
