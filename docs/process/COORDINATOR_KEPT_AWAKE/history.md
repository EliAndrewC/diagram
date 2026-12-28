## A repair whose builder's start hangs beside promotion's step (2026-12-26, 525 T09)

- **Weighed**: a repair promotion leaves to its thread counted the runner's until a builder starts, or counted open once none has in 15
  minutes. The longest brief on the log took 10.
- **Rejected**: the runner's until it starts: a brief that hangs, or a runner stopped for good, would be told to no one.
- **Taken**: `unheld_repair_said`, as it now stands.
- **Reopens**: a repair named so whose builder was only slow to start.

## One owed item given to three helpers (2026-12-26, S1886)

- **Measurements**: #585 laid 4 times in 15 s and #587 4 times in 10 s; 4 of the 5 turns the GM did not start from 06:41Z to 09:42Z came of it
  (`l7r-lane/watchdog.jsonl`).
- **Weighed**: the repeat dropped as it reaches the desk, or never said by the wait, which now steps on past what it said.
- **Rejected**: dropped at the desk alone: it cannot tell a repeat from a second event in the same words, and a lane's line is never dropped.
- **Taken**: `desk_answers_first`, as it now stands: the wait says each thing once, and the watchdog's finding on that item waits its hour.
- **Reopens**: an item due that reached no helper, or two at once.

## Dead names on the priority's list, and priorities that wait rightly (2026-12-26, S1273)

- **Measurements**: of 57 names listed, 7 had moved to another id, 4 had a box nowhere and 2 stood in a builder's tree alone
  (`make builder-next`, `git cat-file` over every branch, a search of every worktree).
- **Weighed**: which names are looked up: those the ranking gives no reason for, or all it offers no work of.
- **Rejected**: the first: a note or a hold can go on naming a task that has moved.
- **Weighed**: a GM's mark found nowhere taken off in the lane's log, or told first.
- **Rejected**: the log alone: the mark is the last sign of work he ordered.
- **Taken**: `watchdog_idle_wake`, as it now stands.
- **Reopens**: a live task taken off the list, or a priority silent under a reason that nobody was working to lift.

## A finding that only has to be filed wakes nobody (2026-12-26, S1828)

- **Weighed**: which of the watchdog's lines ask for a fixed command alone: 10 wakes in the week to 2026-12-26 asked for a filing.
- **Rejected**: the runner repeating its own work unseen (the disk sweep, a research place, its restart): the line says that it failed.
- **Taken**: `filing_wakes_nobody`, by the way a busy day is filed (`COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed`).
- **Reopens**: another line that is only ever answered by its command, or a filing left waiting a day.

## What would wake the session goes to a helper first (2026-12-26, S1844)

- **Measurements**: 21.5 turns an hour that the GM did not start on 2026-12-25. 188 of the 228 ends of commands and agents were of ones launched in such a
  turn. Of 29 watchdog wakes spread over the day, 4 needed the session (method and the other sources: S1844's section).
- **Weighed**: fewer kinds of wake, each mended at its source; a lower rate, wakes held and joined; or the work done elsewhere.
- **Rejected**: source by source: seven tasks had done so by that evening, and 13 an hour were left. Held and joined: a true finding would wait.
- **Weighed**: one helper at a time, or one for each arrival.
- **Rejected**: one at a time: 103 of the day's 206 wakes came within 5 minutes of the one before, and would have waited.
- **Rejected**: every builder told to write to the desk, not the session: in the week to 2026-12-26, 3 of 2,297 builders wrote to it unasked (S1844's repair).
- **Taken**: `desk_answers_first`.
- **Reopens**: news a helper kept to itself, or over 4 wakes an hour besides news (`docs/process/audits/session-desk.md`).

## What the desk still let through (2026-12-26, S1925)

- **Measurements**: 15 turns the GM did not start from 09:41Z to 13:20Z on 2026-12-26, 4.1 an hour (`make screen-turns`). 10 came of asks past three helpers at work: 4
  wakes, 5 ends of agents the session then started, 1 word about one of them. 1 was the memory limit's daily change; the first 34 helpers took 6 minutes at the median, 25 at most (`watchdog.jsonl`).
- **Weighed**: a fourth helper, or an ask that waits for a place.
- **Rejected**: a fourth: each holds a session's memory, and a place came free within 5 minutes in all four cases.
- **Taken**: the wait in `desk_answers_first`, 10 minutes at most, with the reader for an ask that judges the desk: three helpers judged #587 and called
  whole what a reader of the session's found wanting in two places.
- **Weighed**: the words of `session-desk.md` alone against a deletion, or a guard.
- **Taken**: `desk_deletes_nothing`: the words were added after 28 GB of kept scratch was deleted, and nothing held them.
- **Reopens**: an ask that waited and should not have, or a helper refused what it had to delete.

## A process change that does ongoing damage skips the desk (2026-12-26, 529 T06)

- **Weighed**: a helper of the desk told of it first, as of the other findings, or the session woken at once.
- **Taken**: `desk_answers_first` lets it by with the three others: work is lost for as long as it goes on (529 FR-013).
- **Reopens**: such a wake that asked nothing of the session.

## A new task's file, not yet added, held as unfiled too (2026-12-26, S2047)

- **Weighed**: a further attempt after 494 T51, not enough because a plain bug: its hold never read a file git does not track. The hold
  names every new file of the coordinator's, or leaves out those of a feature HEAD does not hold.
- **Rejected**: every one: such a file may be the draft of a feature still being written, which `make file-staged` leaves for that reason.
- **Taken**: `wait_for_conditions` as it stands: a task has since become a file of its own. The command it gives names each new
  file in `FILES=`, since a filing leaves a new one under `specs/` out unless it is named.
- **Reopens**: a new file of the session's left lying past a Stop, or an agent's draft held as the session's.

## A refused filing waits an hour (2026-12-26, S1419)

- **Measurements**: 83 to 173 s after each promotion, 6 to 12 before (`lane.jsonl`).
- **Weighed**: a further attempt after 502 T38, e5924cd394 (2026-12-24) and 525 T09, not enough because other causes: a thread, or an hour between tries.
- **Rejected**: a thread: the runner's restart would wait for it.
- **Taken**: `filing_wakes_nobody`, as it now stands.
- **Reopens**: a finding still unfiled a day on.

## The runner's filings made beside a batch's checks (2026-12-26, S2049)

- **Measurements**: 34 s for one filing and 54 s for two, each between two batches with every change behind waiting (`lane.jsonl`,
  2026-12-26); 12 filings that day over 163 batches.
- **Weighed**: a further attempt after 502 T38, e5924cd394, 525 T09 and S1419, not enough because other causes: each took one piece of work
  out of the gap between two batches, and a filing that succeeds stayed in it. The filings on a thread beside the next batch's run, or on one after the batch.
- **Rejected**: after the batch: S1419's reason stands, the runner's restart onto a newer tool would wait for the thread. Beside the run
  it does not: the checks take minutes, and the restart comes after them.
- **Taken**: `filing_wakes_nobody` as it now stands. What is found with no batch to follow waits for one, as before; a failed test's
  report now waits for the next batch too.
- **Reopens**: a finding still unfiled a day on, or a run that waits for its filings.

## `make owe` no longer passed over as a waiter (2026-12-26, S1544)

- **Weighed**: a further attempt after 489 T78, not enough because other: its list of waiters was right when written, and 526 T20 then
  ended `make owe`'s wait and left the name there, so one that hung was never said. The name dropped, or kept.
- **Rejected**: kept: the target now returns at once, so one still for 20 minutes is hung.
- **Taken**: `still_command_said` as it stands, `owe` out of its waiters.
- **Reopens**: a `make owe` said as still while it was at work.

## Work left outside the designated set is no finding (2026-12-27, 531 T02)

- **Weighed**: a further attempt after 511 T21 (`history/07.md`), 477 T487, 497 T16 and "Notices that led to no act" (`history/08.md`), not
  enough because too loose: none knows of work left standing on purpose. The watchdog stopped while `make designate` stands, against each finding asking the set.
- **Rejected**: stopped: the GM asked for it to be on ("will just work as intended when running in this mode").
- **Weighed**: 511 T21's refusal to silence a fault under a pause or a hold. It stands: a designation names which work goes on, so what
  stands still outside it agrees with the setting, and every other fault of the line is said.
- **Taken**: `watchdog_idle_wake` as it now reads. A lane repair's tree and a member's, its box open or closed, are said as before.
- **Reopens**: a wake under a designation over a tree or a task outside it, or a member left standing with nobody told.

## A stage's usual time that climbs over days (2026-12-27, 530 T12)

- **Measurements**: landings went from a few minutes to over half an hour in a day or two, 2026-11-28, and nothing said so. Validation's median
  went from 4 minutes to 20 by 2026-12-09 and to 86 by 2026-12-18; `progress_judged` compares a run with the ten before it alone.
- **Weighed**: a further attempt after feature 171, S1927, S1957 and S968 (`TARGET_TIME_RATCHETED`), not enough because other: the first
  judges make targets with a pinned row, the next two hold figures to fixed limits, of which validation has none, and the last looks for a jump in a crate's tests.
- **Weighed**: what a climb is told by - a tier's median, or the median and the minutes a change carried together; and the share it must have grown by.
- **Rejected**: the median alone: it would have told of promotion on 2026-12-20 and 2026-12-25, when each run carried more and each change cost less.
  The GM, 2026-12-26, wants no such growth held against it (`TARGET_TIME_RATCHETED.finished_tasks_looked_at`).
- **Rejected**: 1.25 times: 7 wakes over the same log for 1.5's 4, the first 2 hours sooner.
- **Weighed**: held to the week just before, or the week around the day a week before.
- **Rejected**: the week just before: a slow climb is half in it.
- **Taken**: `slow_climb_told`, figures in `measurements/2026-12-27/530-t12-slow-climb/results.md`. Answers RN-022 with `slow_climb_told`.
  Answers RN-024 with `slow_climb_told`. Answers RN-192 with `slow_climb_told`. The regular look and the judgment they ask for are the process reviewer's.
- **Reopens**: a climb told where no step had grown, or a week in which a stage's median and minutes a change both stood at
  twice those of its best earlier week with nothing told.

## Builders past a count lowered under them (2026-12-28, S1891)

- **Measurements**: of the 6 wakes over the builder count to 2026-12-28, 3 followed the count being lowered with no
  builder started since (2026-12-24T10:51Z, 2026-12-26T08:10Z and 12:10Z, `l7r-lane/watchdog.jsonl` beside `builder-pool.log`), which no
  act could mend. From 2026-12-20 to 2026-12-28, 99 in 100 waits from one compiling builder's release to the next were under 55 minutes.
- **Weighed**: a further attempt after 511 T21 (`history/07.md`), not enough because too loose: it compared the builders with the count now in
  force alone. The start past the count told by the number rising between two checks, or by the count each taken tree's line carries.
- **Rejected**: the number rising: a builder back in a tree it held raises it with no new task started.
- **Taken**: `watchdog_idle_wake` as it now reads. A wake for a builder started past the count stands at 10 minutes.
- **Reopens**: a builder started past the count and not said, or one hung under a lowered count found by hand first.

## A helper's scratch in a folder of its own (2026-12-28, S1959)

- **Weighed**: a further attempt after S1925, not enough because too loose: it let pass any path that opened `/tmp/desk-`, so on 2026-12-26 a
  helper's `rm -rf /tmp/desk-*` took about 20 files of other helpers' scratch (`watchdog.jsonl`, 14:28:40Z).
- **Weighed**: patterns refused alone, or a folder for each helper too, which the guard knows.
- **Rejected**: patterns alone: a helper could still delete another's file by its full name, a name two of them may both choose.
- **Rejected**: a pattern let by inside the helper's own folder: `rm -r` of the folder does as much, and one plain form is easier to keep to.
- **Taken**: `desk_deletes_nothing` as it now reads. The number is the time of the start, never given twice, as a count would be once a folder is
  gone. A helper started with no folder, by a watchdog that runs older code, may delete any scratch of the desk's written out in full.
- **Reopens**: a helper that deleted another's scratch, or one refused its own.

## The watchdog's own waiter ended by its hook's time limit (2026-12-28, S1993)

- **Measurements**: the lock taken at 2026-12-25T16:57:22Z was last seen held at 2026-12-26T16:57:19Z, the 24 hours of the entry's `timeout`. The
  finding (16:59:34Z) went to the desk, and at 17:02Z the lock stood free. The watchdog's longest run on its log is 5.8 hours.
- **Weighed**: a first attempt: the waiter replaced at every Stop, or only once old.
- **Rejected**: at every Stop: each new one counts its 3 minutes from its own start, so turns that end close together would hide an outage.
- **Weighed**: an old waiter that ends by itself, or only once another waits for its lock.
- **Rejected**: by itself: nothing would watch till the next turn's end.
- **Rejected**: a longer `timeout`: it moves the hour and mends nothing.
- **Taken**: `watchdog_guarded` as it now reads, and `desk_answers_first`: a waiter gone all the same wakes the session, whose turn's end starts one.
- **Reopens**: a `guard-gone` finding with no kill of the session's processes behind it, or more than one `aged` line a day.

## What asks nothing is kept, and news for the GM is told together (2026-12-28, S2441)

- **Measurements**: from 12:00Z to 14:00Z on 2026-12-28, 8 of the 21 turns that the GM did not start were the watchdog's: three of a process change's
  damage whose task was filed, one of its own waiter gone, three of news, the last with one matter told twice (`watchdog.jsonl`).
- **Weighed**: a further attempt after 468 T129, 477 T486, T546, T547 and T558, 524 T13, 526 T20, 531 T02, S1509, S1532, S1780, S1793, S1828,
  S1832, S1842, S1844, S1877, S1886, S1925, 529 T06 and S1993, not enough because too loose: each named what may skip the desk. 529 T06's
  Reopens was met, a wake that asked nothing. S1993's one was foretold: a guard begun before it landed ran out its 24 hours.
- **Weighed**: damage logged alone, or handed to a helper.
- **Rejected**: a helper: the task is filed before the damage is said, so it would find nothing to do.
- **Weighed**: the watchdog's waiter gone, logged or said after some hours.
- **Rejected**: logged alone: with no turn the watchdog could then die unseen. Said once it has been gone an hour.
- **Weighed**: which news waits: told by the helper's word, or by the kind of ask it had.
- **Rejected**: none, since the GM said of S1780 "it's bad to wait!" and S1844 had it that "a true finding would wait": both are of findings that
  somebody must act on, and those go at once still. Of news nothing is done while it waits. The GM was told that news would
  be given together, and has not approved the 4 hours: a question on them was cut by `escalation-check`, as a setting.
- **Rejected**: by the ask: one on a slow run may find a stopped lane.
- **Taken**: `asks_nothing_kept`, and `desk_answers_first` and `GM_ESCALATIONS_FILTERED.gm_news_kept` as they now read.
- **Reopens**: work that stood still told late since its helper wrote `GM:`, or a watchdog that died unseen with its waiter gone.

## One repair carried through a chain of the session's own jobs (2026-12-28, S2442; the GM)

- **Measurements**: 139 turns from 2026-12-25T20:48Z to 12-28T14:56Z were opened by the end of a command, 89 with `WAKE_OK=`, 50 without; 95 of those
  commands were sent in a turn that the GM had not opened (counted 2026-12-28, the session's transcript).
- **Weighed**: a further attempt after S1532, S1780, S1844 and S1877, not enough because too loose: S1532's `WAKE_OK=` had no bound, and S1780's
  `BY_HAND_OK` opens as many commands again and stood in each job of the stopped promotion; and other: S1844 took the wakes of the watchdog and
  left the session's own jobs with it, and S1877 mended the count, not the wakes.
- **Weighed**: every second `WAKE_OK=` in 30 minutes refused, or any further job in a turn that a job's end opened.
- **Rejected**: the token alone: half the wakes had none, 56 of the 125 refused stood in a turn of the GM's, and 3 of 6 sound uses were stopped.
- **Taken**: `one_wake_kept`, whatever the job runs. Replayed over those days it refuses 73 of 214 jobs, 18 of them without the token.
- **Weighed**: a job counted when sent, or once the call has passed. **Rejected**: when sent: a command mended after another guard's refusal
  would be the second.
- **Weighed**: the unfiled hold passing a file under two minutes old, or seeing the filing. **Rejected**: the age: a file truly left would pass its Stop.
  **Taken**: `wait_for_conditions` also sees a filing by the gate's own program, as the lane's runner files; the Reopens case of "The line
  `UNFILED_OK`, and what a running filing is" (2026-12-24).
- **Reopens**: a matter handed to the desk that came back undone in more than 1 of 10 (GUESS), or over 4 turns an hour that the GM did not start.
