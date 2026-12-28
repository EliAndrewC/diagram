How long the builders of speed-ups waited on timed trials, and whom a line at 10 minutes would have stopped (S2365), read on 2026-12-28 from
the builders' transcripts.

- `python3 -I trial-minutes.py <from> <to>`, run from a tree, gives the figures, a task's name after the two times its trials. `day.txt`: sessions
  begun 2026-12-27T06:20Z to 12-28T10:40Z.
- 325 sessions, 76 on a task whose `type` is a speed-up and no measurement; 25 of the 76 timed for a minute or more, 207 minutes in all, all of it waited
  on, but where trials ran beside each other or beside other calls.
- Refused at 10 minutes: 2, with 53 minutes still to come. S1111 50.1 of 62.0, S2348 2.7 of 14.6. S2313 passed 10 with its last trial.
- **Judged by the calls alone**, whatever the task: 44 sessions, 310 minutes, and two more refused, S2326 (23.0) and S2296 (18.0). Both are measurements,
  and their calls were runs of `make pace`, minutes long, with `time` before them. So the task's type is asked too.
- S1111's own trials, 08:10 to 09:32Z: builds and runs of up to 609 s, several side by side, one call standing 1,195 s, with 25, 20 and 9 runs of each
  version at the end; load 39 to 49 on 22 cores. `make how-sure` answered CANNOT TELL.
- **What one pair takes** (S1111's calls): its builds for the timing were open 198 to 605 s each; three runs of each side of its smaller case 94 s, a
  clone among them.
- S2307's `trial-waits.py` finds 8.6 minutes in 3 sessions begun since 2026-12-28T06:50Z and none of S1111's, since it knows a trial by its script's name.
- **Calls that typed `L7R_GATE_OWN_BUILD=` or `L7R_GUARD_OWN_BUILD=`** from 2026-12-27T20:00Z to 12-28T10:40Z: 187, of which 124 hold no timing word (`time`,
  `TIMEFORMAT`, `hyperfine`, `how-sure`, `perf_counter`), by a search of every builder's Bash calls that is not kept.
- Limits: a script changed into a trial by `sed`, a trial put in the background, and a build for a trial in a call that times nothing are not seen.
