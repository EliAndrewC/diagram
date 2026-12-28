# How long a freed builder's place stands empty, and why (S2641, 2026-12-28)

**Figures.** measured 2026-12-28 (`places.py` beside this file, over `l7r-lane/lane.jsonl` and `builder-pool.log`, unless a line says otherwise)

| | 18:18Z to 19:15Z, six allowed | 00:00Z to 19:15Z |
|---|---|---|
| all six at work | 66% | the count allowed moved in the day |
| five at work | 29% | |
| four at work | 5% | |
| places filled again | 21 | 325 |
| from a place coming free to the next builder started | median 47 s, 90% within 104 s | median 44 s, 90% within 122 s |

**Which count was right.** The log's `run-places` line. The tally that gave six at work 26% of the time paired starts and ends by task. A
task briefed again has its new start logged before its last builder's end, in one pass, so the tally took S2592, S2605 and S2616 as ended
while they worked: S2605 was at work from 18:51:47Z to 19:18Z, which is the gap "open since 18:52Z". Each line's `utc` is when its pass
began, up to two minutes before the start itself. No place was held by a tree whose builder had ended, but for one kept on purpose: S2621,
stopped at 19:02:02Z, was to be briefed again in its tree. S2635 took the sixth place at 19:05:34Z, so S2621 waited until 19:13:17Z.

**The three causes.**

- A tree whose builder has ended: none counted as filled, but for the case above.
- From an end to the next start: all of the empty time that had a task to fill it. The runner's thread of picks was sampled for 60 s
  (its children and processor time in `/proc`, every 20 ms, from 19:20:13Z): 41 s of processor time, and 21 s of one pass before its
  first pick. The landing's look took 3 s and the research places' look 17 s, though research is switched off. After the picks each notice
  ranked every open task again. A builder's brief and launch then take a median 11 s (487 starts since 2026-12-27).
- Overlaps: 0 minutes. A task's file overlaps by its `touches` field alone, and 7 of the 99 designated tasks' open files have
  one (S863 and S1635, closed, have one too). Of those only S1635 was at work in the hour, when every place was full.

"No task can start" was true as it was written: S2621 and S2635 were filed or designated within the minutes before they started.

**Not measured**: the time after this change, since the runner takes it up once promoted. A ranking (3 to 5 s) and the brief and launch
(11 s) remain, so 15 s is not reached at the median by this change alone.
