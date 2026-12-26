## Each Stop guard's seconds kept (2026-12-09, 477 T258)

- **Weighed**: timing a guard by hand when a Stop is felt to be slow, or a row for each guard at every Stop.
- **Rejected**: by hand: `pool-idle-hooks` stood at 22 to 60 s a Stop, against 1.2 s for the other six together, until each was timed so.
- **Rejected**: an entry of the guard log's own kind for each: `make audit` would count it as a guard's firing.
- **Taken**: `guard_seconds_kept` for the two stop events, with one earlier file kept.
- **Reopens**: the rows already gone when a slow guard was asked about, in more than 5 of the last 50 landed tasks (10%, a GUESS). One
  file lasted about 14 hours on 2026-12-25; S1476 made it 12 MiB, about 41 hours.

## The slow guards of every other event (2026-12-09, 477 T284)

- **Weighed**: rows for the stop events alone, for every guard of every event, or for the slow ones of the other events.
- **Rejected**: the stop events alone: a commit's 9.0 and 14.1 s lay in guards that no row named, `feature-approval-hooks` and
  `ledger-hooks` once each was timed (commit 7530be67f6).
- **Rejected**: every guard: dozens of rows on each tool call, of which only the slow ones are read (the header of
  `rust/guard/shared/hooks/src/protocol/timing.rs`).
- **Taken**: `SLOW_SECS`, at one second.
- **Reopens**: a guard over a second that no row named.

## A slow hook is asked why (2026-12-09, 477 T288)

- **Weighed**: a figure that every event's hook is held to, against asking why a slow one is slow.
- **Rejected**: a figure held to: the GM asked for the reason and allowed that it may be good enough (his words of 2026-12-09, 477
  request.md).
- **Taken**: `other_hook_asked_why`, with no gate, asked by a filed task: 477 T288, then 501 T08 of the prompt and 527 T70 of the tool
  events.
- **Measurements**: the first asking cut a Stop on a transcript of 765 MB from a median of 7.63 s to 1.34 s (6 runs each, commit
  68f4257ba9).
- **Reopens**: a ruling that sets a figure.

## A row for each part of a guard (2026-12-16, 477 T627)

- **Weighed**: one row for each guard, or one for each timed part of it as well.
- **Rejected**: the guard's row alone: where a guard makes several slow reads it cannot say which of them spent the time (`timing.rs`, the
  comment on its parts).
- **Taken**: a part's row beside its guard's and kept by the same rule, in `guard_seconds_kept`.
- **Reopens**: a slow guard whose parts had to be timed by hand, in more than 5 of the last 50 landed tasks (10%, a GUESS).

## One second for the Stop (2026-12-16, 477 T648)

- **Weighed**: the GM's figure for the total, and how it is held: on computing alone, on computing and waiting each, or on both together;
  and a notice at the end of a turn that passed it.
- **Rejected**: computing alone: a sleeping guard would pass. The Stop's one long wait then was up to 10 s for a starter of the lane's
  watchdog (477 T648's plan section).
- **Rejected**: a second for each: two seconds would pass.
- **Rejected**: the notice: it would wake the coordinator's whole context (the same section). The `(all)` row is the report of each turn
  that the task asked for.
- **Taken**: `stop_under_a_second`, `llm_check_apart` and the `(all)` row of `whole_time_kept`. 
- **Measurements**: the coordinator's Stops took a median of 4.6 s over 15 turns (the task's line), and once 477 T627 was live 0.32 to
  0.35 s on three Stops, the 10 s wait aside (its plan section).
- **Reopens**: a Stop check that asks an LLM, whose budget has then to be set.

## The test taken out of the ordinary runs (2026-12-17, 477 T711)

- **Weighed**: the guards' computing held in a truer world, a measurement the lane reports, or the test left out until one of them is built.
- **Rejected**: the test left where it was: it measured 4.656 s on a loaded machine, 3.000 of them computing, and its red
  (check-2997) froze every promotion, while live Stops had a median of 0.46 s that night (477 T711's plan section).
- **Taken**: the test ignored, and run by hand. The other two were left to a later task, 494 T20.
- **Reopens**: 494 T20.

## A prompt's whole time (2026-12-21, 501 T08)

- **Weighed**: a prompt's slow guards alone, as for the other events, or its total on every call.
- **Rejected**: the slow guards alone: they gave 189 rows and no number of prompts to set them against.
- **Taken**: `whole_time_kept` for a prompt.
- **Reopens**: another event whose usual time has to be known.

## An ident of its own (2026-12-25, 528 T30)

- **Weighed**: `GUARD_FIRINGS_LOGGED`, `HOOK_EVENTS_LOGGED`, `TARGET_TIME_RATCHETED`, `TIME_THE_GOAL_COUNT_THE_GATE`, or an ident of its own.
- **Rejected**: `GUARD_FIRINGS_LOGGED`: it records what a guard did, and most of these rows are of guards that did nothing.
- **Rejected**: `HOOK_EVENTS_LOGGED`: it is a feature's record of its events, and holds no guard's time.
- **Rejected**: `TARGET_TIME_RATCHETED`: its ceilings are of `make` targets, come from their own past times, and refuse.
- **Rejected**: `TIME_THE_GOAL_COUNT_THE_GATE`: it says how a speed change is judged, not how long anything may take.
- **Taken**: this ident, the rows among its rules, since the total is what the second is read against. No behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-07-26Z/` - 879 of 1,831 Stops at or past one second in 27.8 hours, the median 0.856 s, at a load
    average of 55; `escalation-hooks` had the most seconds of them. The two faults it shows are filed as 527 T69 and 527 T70.
- **Reopens**: a rule of how long a hook may take found in the code that this card does not hold.

## The prompt waits for no reading of what is owed (2026-12-25, S1549)

- **Weighed**: each reading made faster in place, the lines dropped from the prompt, or the readings made beside the session and kept.
- **Rejected**: faster in place: 494 T93 and 501 T08 each cut one reading, and the prompt was slow again within days, since on a loaded
  machine every git run waits its turn.
- **Rejected**: the lines dropped: a trigger stood unruled for hours before the prompt named it (`ROUND_ARBITER_RULES_AT_TRIPWIRE`).
- **Taken**: `prompt_reads_after`.
- **Measurements**: 899 prompts of the coordinating session, to 2026-12-25: a median of 1.85 s, a tenth past 3.74, the longest 17.5. In
  the 608 whose `escalation-hooks` passed a second, it took 1.75 s on the median and every other guard together 0.21; what is outside the
  guards took 0.13 of all 899. One quiet run of it made 29 git runs in 0.6 to 0.9 s (S1549's plan section says how each was read).
- **Reopens**: a prompt's `(all)` row past one second in more than 5 of the last 50 landed tasks (10%, a GUESS).

## The watchdog says a slow hook (2026-12-25, S1549)

- **Weighed**: a wake for every slow run, one an hour while it lasts, as the lane's stalls are said, or one for each cause.
- **Rejected**: every run: a tenth of the prompts were past 3.7 s.
- **Rejected**: hourly: the task asks for once a cause, and a cause under repair for days would be said all that time.
- **Rejected**: a cause at its first slow run: 63 causes in 27 hours, and fifteen of the last 20 were of guards slow four times or fewer
  on that event in all that time.
- **Taken**: `slow_hook_said`, the cause named by its event and slowest step, once its slow runs took 30 s together: 33 causes in the same
  27 hours, 25 of them in the first 6, as every standing cause was new then, and 8 in the 21 after.
  One prompt of 10 s is said at its first run (`PROMPT_S`), the wait the GM reported; it added no cause to the 33.
- **Reopens**: the GM saying himself that a hook is slow where no wake had said it.

## The tool events' slow guards asked why (2026-12-25, S1476)

- **Weighed**: for the check state's write under its lock, the disk space allocated before the rename, an exchange of the two files, or the
  state cut into a file a page.
- **Rejected**: the space allocated first: as quick as the exchange, and one more step.
- **Rejected**: the state cut up here: it is the larger work, and the wait was the disk's. Filed as S1736.
- **Rejected**: the exchange for `arbiter-owed.json`: a question asked of the arbiter stands there alone, and the file is small.
- **Taken**: what each was slow on and what was cut, under `other_hook_asked_why`, and `ROLL_BYTES` at 12 MiB, in `guard_seconds_kept`.
  `check-bundle-hooks` and `checks-hooks` write a check state of 10.6 MB under one lock for every tree, and a rename over a file makes ext4
  write it to the disk first, so the others waited for that. It is now exchanged (`l7r_os::file_swap`). `batching-hooks` truncated its line of
  60 bytes at each lookup, which ext4 writes at the close, and now writes it in place. `blocked-fetch-hooks` parsed all 49,573 lines of the
  attempts log for one URL, and now those that name it. `conflict-marker-hooks` put each question to git twice, and now once.
  The price: a machine that stops within about half a minute of a write can leave such a file empty, which reads as none: the checks'
  rounds, a plan review's hold, a page's earlier texts or a session's lookups are then counted anew.
- **Measurements**: the replay of the hooks in a scratch clone, old and new by turns.
  - `measurements/results/2026-12-25T22-40-00Z/` - six launches at once ended in a median of 2.64 s against 7.94 and 10.17, one launch in
    0.57 against 1.44 and 1.81, a fetch in 0.79 against 3.19. A commit took 0.90 against 0.96, within the old way's own spread, so no gain is
    shown there. The lookup's window was timed only as a bare write: at the most 7 ms against 2.5 s.
- **Reopens**: the check state found empty after the machine stopped, or one of the five guards past a second in more than 5 of the last 50
  landed tasks (10%, a GUESS).

## The other hook states no longer wait for the disk (2026-12-25, S1737)

- **Weighed**: for a small state replaced at an event, the rename or truncate as it was, the exchange, or a write in place.
- **Rejected**: in place for a state read as a whole: a reader that takes no lock could see a part of it. It is taken for the one-line
  prompt turn of `agent-stall-hooks`.
- **Rejected**: the exchange for a record kept for good: the owed list and the rulings (`l7r-owed.jsonl`, `l7r-promises.jsonl`), the
  pool's holds and the lane's log.
- **Taken**: the exchange (`l7r_os::file_swap`) for the states made again, under `other_hook_asked_why`: the stall scan's types, the
  escalation state and the prompt's readings, the agents' uncommitted edits, the lane's hold and its read mark, the reversal index, the
  pairing state and the review rounds, the marks of what was said and the permits, and the caches kept between runs, of which the
  pool's ranking is 13.6 MB. The notes in `background-runs`, the turn's mark in `gm-shown` and a session's claim on its tree keep the
  truncate, since their readers take every file of the directory. The price is the one of S1476 above: after the machine stops such a file can be found empty. The hold then still reads as a hold, its reason lost. The read mark reads as none, so the
  lane's old lines are said once more.
- **Measurements**: the ways of replacing a file, 1,000 each in a random order, at load 22 to 39.
  - `measurements/results/2026-12-25T23-42-00Z/` - at 200 bytes the exchange took a mean of 0.56 ms and 1.7 ms at the 99th percentile,
    the rename 8.84 and 174.9, the truncate 10.15 and 184.1. No hook was timed whole, so the gain of a whole prompt or Stop is not shown.
    An earlier run with all the ways on one file showed no clear gain, and its figures stand in `commands.txt`.
- **Reopens**: one of these states found empty after the machine stopped, with work lost by it.

## A slow hook is told from a stalled machine (2026-12-26, S1803)

- **Weighed**: a hook named by the seconds of its slow runs, as it was, by its share of slow runs, or by whether others were slow beside it.
- **Rejected**: the seconds together (`WORTH_S`, 30): the three wakes they gave each named a hook in a stall of the disk.
- **Rejected**: others slow beside it, as the sign of a stall: `check-bundle-hooks` and `checks-hooks` wait on one lock, and 60% of their slow
  runs had another beside them. It is kept only for where the sampler took no sample.
- **Rejected**: a row for every hook call, to count the quick runs: some 5,000 an hour, where the event logs hold each call already.
- **Taken**: the share, under `slow_hook_said`; `stall_recorded`; and the tool in a slow row, under `guard_seconds_kept`.
- **Measurements**: every guard's run past 3 s in 33.6 hours, joined to the event logs and to the sampler's pressure.
  - `measurements/results/2026-12-26T01-41-00Z/` - 624 of 2,024 lay in a stall. Outside one, `escalation-hooks` was slow in 11.7% of Stops and
    `check-bundle-hooks` in 4.1% of Agent calls, while the three hooks of the wakes stood at 0.03% to 0.4%.
- **Reopens**: a wake for a hook with nothing to mend, or the GM saying himself that a hook is slow where no wake had said it.

## The Stop reads no log for what is owed (2026-12-26, S1818)

- **Weighed**: the conditions read faster at the Stop, read by the detached reading the prompt already goes by, or not asked at the Stop.
- **Rejected**: read faster: the answer stands in two logs that change every minute, so nothing kept of them would serve the next Stop.
- **Rejected**: not asked: a held condition the session was told of at no Stop would stand until it went idle.
- **Taken**: `stop_reads_kept`. Beside it, under `stop_under_a_second`, the unfiled rule asks git of the paths it can name alone, and looks
  for a running filing before it asks git anything. The rules leave a row each and the row `escalation-hooks/promise`, their sum, is gone.
- **Measurements**: the coordinating session's 691 Stops in the day to 2026-12-26T02:40Z: the seven rules took 1.57 s on the median, a tenth
  past 3.66. The first run in a new process, at a load near 30 to 40: the conditions 1.73 s before, 0.007 with the owed list after; the
  unfiled rule's changed files 1.40 s before, 0.12 after (S1818's plan section says how each was read).
- **Reopens**: `docs/process/audits/stop-rules-quick.md`'s figure, or an owed item whose condition held and that no Stop and no wake named.

## A slow hook is filed by the runner, by its share or its seconds (2026-12-26, S1828)

- **Weighed**: a hook filed from 1 slow run in 100, in 20, or by the seconds it loses in a day. The wake at 03:17Z was for a hook slow in 33
  of 2,884 runs.
- **Rejected**: 1 in 20 alone: in the record of 2026-12-26T01-41-00Z the hook that lost the most, 3,461 s, was slow in 3.0% of its runs.
- **Taken**: `slow_hook_said`: 1 in 20, or 200 seconds in a day, which files each hook that lost 316 s or more in that record's 33.6 hours and
  not the next, at 210.
- **Reopens**: `make watchdog-report` showing much time lost by causes under both, or tasks filed for hooks with nothing to mend.

## A Stop reads a long log only as far as its answer (2026-12-26, S1475)

- **Weighed**: for the hand-ins waiting under a hold, a count kept beside the session as the owed conditions are, or one made only when a
  line needs it. For who launched a live run, a kept index of the event logs, or a reading from their end.
- **Rejected**: the kept count: nearly every Stop under a hold says no line, so there is nothing to keep it for.
- **Rejected**: the index: a run's launch is written as it begins, so a log's last minutes hold it, and an index is one more file to write.
- **Taken**: under `stop_under_a_second`: the count when it is asked; before the whole question of a dispatch owed, a look at the few lines
  that could owe one, under a hold alone; and each event log read back to 10 minutes (`LATE`, a GUESS) before the run began.
- **Measurements**: from 05:00Z to 10:40Z of 2026-12-26, 12 of 185 Stops passed a second, 3 of them for another reason than these two.
  - `measurements/results/2026-12-26T10-57-00Z/` - old and new by turns. The hold: 0.34 to 0.75 s before, 0.04 to 0.21 after (`make how-sure`:
    BETTER). The launch: 0.14 to 1.65 s before, 0.002 to 0.19 after, over runs begun 2 minutes to 10 hours ago (CANNOT TELL, the ages being
    unlike; 156 to 525 MB were read before). The whole Stop is not yet timed in use.
- **Rejected**: for now, a lighter reading of the lane's log at a Stop with no hold, some 0.3 s, and of the turn's tool results by
  `pair-hooks`, some 0.01 s: both stand under the second.
- **Reopens**: `stop-times.sh` over a day with more than 1 in 50 Stops (a GUESS) past the second outside a stall, or a live run let go because
  its launch line stood more than 10 minutes behind its stamp. The watchdog files a slow hook by `slow_hook_said`.

## The budget's test asks the shipped guard (2026-12-26, S1906)

- **Weighed**: the test asking its own test build, the shipped guard run as a program, or a measurement of its own beside the crate, as commit
  3420751df6 had it (`refs/l7r/keep/guard-profile`, never landed).
- **Rejected**: its own build: the second is a claim of the shipped one, and to be fair to the test eight crates stood optimized in every
  builder's compile, though the test was run by hand alone.
- **Rejected**: a measurement of its own: the same small world written a second time, in shell, for no more than the test says.
- **Taken**: `stop_under_a_second`, the shipped guard asked, or the one `GUARD` names. The test stays out of the ordinary runs.
- **Measurements**: five runs at load 42: 0.127 to 0.269 s, 0.11 to 0.15 of them computing. A guard that slept one second first was red at
  1.210 s, and a program that decided nothing was red for leaving no row.
- **Reopens**: the test under the second while live Stops of the same guard pass it for a reason its small world does not hold.

## A Stop's processor time and memory (2026-12-26, S1909)

- **Weighed**: the patterns made cheaper to build, or built for fewer lines. For the hold, an index of the lines or a kept state.
- **Rejected**: patterns rewritten: what they match would change, and the word check alone takes nearly every build away.
- **Taken**: under `stop_under_a_second`: a word check that asks for the verb; the awaiting batches kept by the log's growth; a `Phase` line
  an hour old (`LATE_PHASE`, a GUESS) ends the search for a run's launch.
- **Measurements**: the Stop's processor time fell from 0.36 to 0.20 s and its memory from 26.3 to 19.2 MB, medians by turns.
  - `measurements/results/2026-12-26T15-10-00Z/` - the whole Stop by turns, and its parts alone, old, S1475's and new.
- **Reopens**: the Stop's processor time past 0.4 s on the same world (a GUESS), or a promise that no word check let through.
