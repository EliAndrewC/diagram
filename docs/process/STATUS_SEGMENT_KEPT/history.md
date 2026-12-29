## Made at each redraw, or kept and refreshed (2026-12-06, 470 T162)

- **Weighed**: the line made inside the redraw, against the last one shown while a new one is made.
- **Taken**: `kept_line_shown`, `refresh_beside`, `stale_not_shown` and `waits_when_empty`. The GM reported the gaps:
  `specs/503-top-level-tidy/rulings-2026-12-06.md`. Making the line had taken 92 to 429 ms at a moderate load, and 26 redraws had run
  past the limit in 13 minutes.
- **Rejected**: a program that stays running and refreshes every few seconds: it would use the processor whether or not anyone is
  looking.
- **Reopens**: the GM reading a line as wrong that a refresh had already put right.

## A gap with no cause given (2026-12-06, 470 T169)

- **Weighed**: gaps known only by the status program's own log, against a line that says why.
- **Taken**: `blank_logged`.
- **Reopens**: a gap whose cause the log does not tell.

## A mechanism with an audit entry, or a decision (2026-12-23, 503 T43)

- **Weighed**: the audit entry alone, against a decision the code cites.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: the timeouts still counted below, whose cause has not been looked for.
- **Measurements**: the redraws that still run out of time
  - `2026-12-23T17-31-51Z`: 1,220 since 2026-12-17, 423 of them on 2026-12-22, so the gaps have not ended

## A builder that asked the session something: empty, or waiting (2026-12-24, the GM, 2:30 PM ET; in no task, the commit that adds this entry)

- **Weighed**: (his words stand in the message of the commit that adds this entry) the tree shown as empty at once, as waiting at once, or as waiting once the question has stood.
- **Rejected**: empty: light3 (524 T90) was shown so for 20 minutes while a round arbiter ruled on its question. Waiting at once: it
  would show a fault where there is none.
- **Taken**: `asking_not_empty`.
- **Reopens**: a question that stood past the bound and that the line did not name.

## The kept line read through the gate, or by the script (2026-12-26, S1248)

- **Weighed**: a further attempt after 470 T162, not enough because it took the making of the line out of the redraw and left the start
  of the gate in it: the script asking the gate for the kept line, against the script reading the file itself.
- **Taken**: `kept_line_shown`, read by the script, and `refresh_beside`, started by it. The file has a second line, the time the first
  was made, since the shell cannot ask a file's age without starting a program. The gate is asked only where no line may be shown.
- **Rejected**: a longer wait in the status program: it is a file of the GM's own, outside this repository, and a longer wait hides the
  cause.
- **Reopens**: any timeout in the day S2031 counts. That they end is not shown: in 2 of 39 redraws the shell alone took more than half a
  second to start, which no script can mend.
- **Measurements**: where the half second went, and the old script against the new
  - `2026-12-26T20-46-43Z`: 153 timeouts on 2026-12-25. Of 39 redraws taken apart, 4 passed 0.5 s; in 3 the gate and its refresh took
    507 to 642 ms. By turns, the middle run fell from 54 to 23 ms, and 1 of 111 old runs and none of 112 new ones passed 0.5 s, too few
    to tell the two apart on that

## The timeouts left, and who can end them (2026-12-28, S2031)

- **Weighed**: a further attempt after 470 T162 and S1248, not enough because the shell's own start still stands in the redraw: leaving
  it so, against the status program reading the kept line itself, with no script waited for.
- **Taken**: `kept_line_shown` stands as S1248 wrote it. For the program: a patch, tried on a copy alone. The file is the GM's and every
  project's, so S2238 asks them. How far S1248 lowered the count is not shown: no day of builder load could be read, since a new
  container came without the older log.
- **Reopens**: the count of a loaded day that S2238 takes.
- **Measurements**: what the log held after S1248
  - `2026-12-28T03-46-26Z`: 3 timeouts in 16.8 hours, 2.0 of them at a load of 20 or more, against 153 on 2026-12-25 with 17.2 such
    hours. Two fell at load 57 and 36, and nothing shows the kept line as too old then. The third followed a line 2,808 s old, which
    the patch would not mend

## An answer given, or a named event waited for (2026-12-28, S1930)

- **Weighed**: a further attempt after `asking_not_empty` (2026-12-24), not enough because it read a question as open until the next brief:
  that, against a question ended by the session's answer.
- **Rejected**: by a new brief alone: on 2026-12-26 b12 (S1911) had its answer at 8:11 AM ET and stood as `waiting for an answer` at 8:25,
  when the GM asked why; the work waited for the shared tools to be built.
- **Taken**: `answered_waits`. A report held off with no time or landing named still asks, since nothing it waits for would come.
- **Reopens**: a tree named as waiting that nothing takes up.

## A wait read as a hand-in, and what an empty tree is called (2026-12-29, S2848)

- **Weighed**: a further attempt after `answered_waits` (S1930), not enough for a plain bug in what it reads: b7's report (S2839) named the
  landing it waits for (`until S2834 lands`) and said `not handed in: ...`, which the runner read as `handed in:`. It logged no hold,
  noted `handed in, nothing owed`, and would have left the tree so once S2834 landed.
- **Taken**: `answered_waits` unchanged. The runner's two readings of a STATE ask one function, which tells `not handed in` apart; the hold
  it then logs ends at the landing, and the task is briefed again in its tree (`POOL_TREES_KEPT_BUSY.too_early_held_off`).
  `empty_says_why`: the GM, 2026-12-29: "I don't understand what showing me that B7 is empty is doing if there's not a builder associated
  with it".
- **Rejected**: the report's STATE quoted on the line: it runs to 240 characters. `make lane` and the report hold it.
- **Reopens**: a tree named under `no builder` whose report names a landing or a time it waits for.
- **Measurements**: the new reading over every report in `.git/l7r-reports`
  - `2026-12-29`: of 4,829 whose STATE holds `handed in:`, one is now held off, S2839's, and no finished task is. 49 said in words that they
    had not handed in and were read as if they had; all 49 are read right
