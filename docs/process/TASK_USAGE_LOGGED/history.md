## A line at each hand-in (2026-12-19, 494 T86)

- **Weighed**: which account a line names: the login token's, as the usage hook knows it; that asked of the network; or the one in
  Claude Code's own state file. And whether a task's line holds its whole or what came since its last line.
- **Rejected**: the network, which a hand-in does not ask; the state file, which stays on the account before after a `/login` (both 494
  T86's plan section, D3).
- **Rejected**: what came since the last line: a reader would have to add a task's lines up, where now the latest is enough (D2 there says
  the second half; that it is why the other lost is set here).
- **Taken**: `logged_as_task_finishes`, a line holding the task's whole; `account_never_email`; `unread_is_unknown`; and, of
  `week_and_hours_logged`, the line for a percentage that moves. The GM asked for the percentage, the account, and time, turns and tokens
  a task, where that can be done mechanically (494 request.md, his words of 2026-12-19). Answers RN-016 with `week_and_hours_logged`.
  Answers RN-147 with `logged_as_task_finishes`. Answers RN-214 with `logged_as_task_finishes`.
- **Reopens**: a hand-in refused or held up by its line. Set here, no source giving a trigger.

## What it went on, and the work after (2026-12-19, 494 T87)

- **Weighed**: the minutes from `make task-time`'s report or from the transcripts' own clock; the work after a hand-in written by the
  sampler or by the next hand-in; a repair under its own name or also under the task it mended.
- **Rejected**: `make task-time`'s figures, which overlap where an agent works beside its builder and cannot sum to the wall time (494 T87's
  plan section, D1). The task's line asked for that command's categories, which are kept.
- **Rejected**: the next hand-in, which would leave the last task of a quiet day with no such line. Set in the build, no source recording it.
- **Rejected**: a second copy under the mended task, which would count its tokens twice (D4 there). The task's line put a repair under the
  same task; the build departed from it for this reason.
- **Taken**: `spend_by_rule`, `later_work_its_own_line` and `filled_and_marked`. One sweep took 2.5 s, measured 2026-12-19, at most once
  every 300 s (`docs/process/audits/usage-log-sweep.md`). Answers RN-006 with `spend_by_rule`. Answers RN-016 with `spend_by_rule`.
  Answers RN-019 with `spend_by_rule`. Answers RN-150 with `spend_by_rule`. Answers RN-214 with `spend_by_rule`.
- **Reopens**: a sweep over 10 s (a GUESS), or a task with no `after` line two days after its hand-in, as that audit has them.

## The hours, and a report of the log alone (2026-12-20, 494 T84)

- **Weighed**: the coordinating session's tokens and the tokens by the hour read from transcripts at the report, or logged; an hour's
  line with its price or its raw counts; two lines that share a task summed, joined in a chain, or the larger kept.
- **Rejected**: transcripts at the report: the task forbids it.
- **Rejected**: the sum, which counts shared work twice: 87 pairs of lines shared a task, measured 2026-12-20. The chain, which would
  leave out more.
- **Rejected**: the hour's line with its price, which a later change of price would not reach (494 T84's plan section, D2).
- **Taken**: the hour's line of `week_and_hours_logged`, its counts raw, and `reported_from_log_alone`, the larger of two such lines kept.
  Answers RN-006 with `reported_from_log_alone`. Answers RN-145 with `week_and_hours_logged`. Answers RN-148 with `week_and_hours_logged`.
  Answers RN-214 with `reported_from_log_alone`.
- **Reopens**: a question the GM asks of the week's usage that the log cannot answer. Set here, no source giving a trigger.

## A reading is its own week's (2026-12-20, 497 T47)

- **Weighed**: a percentage named for the login's account, or for the account whose week resets when it says.
- **Rejected**: the login's account: one account's 88% stood under the other's name, turn about with its own 70 to 81%.
- **Taken**: `account_never_email`'s account is the week's owner, each week kept beside the log with its account; a task's line keeps the
  login's, with that account's own last reading.
- **Reopens**: one account's lines holding two weeks turn about. Set here, no source giving a trigger.

## An ident of its own (2026-12-25, 528 T45)

- **Weighed**: `GATE_TIME_ATTRIBUTED`, `HOOK_EVENTS_LOGGED`, `CHECK_PASS_OWES_LEDGER_ROW`, or an ident of its own.
- **Rejected**: `GATE_TIME_ATTRIBUTED`: it books a feature's time by piece in a report made when asked, and says nothing of turns, tokens or
  the week.
- **Rejected**: `HOOK_EVENTS_LOGGED`: a line there is a hook's event, and no hook makes these.
- **Rejected**: `CHECK_PASS_OWES_LEDGER_ROW`: its row is owed by a session for a check's pass, so that how often checks pay off can be read.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed. The hand-ins with no line are 528 T100's.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-46-38Z/` - 1,038 tasks and bundles handed in since 2026-12-20, 8 of them with no line, the last on
    2026-12-21; none of the 1,116 hand-in lines with its tokens or percentage unknown, and no line holding an email.
- **Reopens**: over 1 in 100 of the last 1,000 hand-ins with no line (a GUESS; the first run found 8 of 1,038).

## 2026-12-28: time between two builders has a name (S2209)

- **Weighed**: a first attempt. A task that lay waiting for its next builder and a builder that slept between two wakes were both
  `unattributed`, so nobody could count the first.
- **Taken**: `spend_by_rule` books the time after one builder's last work and before the next one's first as `idle: between two builders`.
- **Rejected**: the older lines written again. None of them says it, so a count over hours before this landing reads 0 there and means nothing.
- **Reopens**: an hour or more of `unattributed` in one task that proves a wait for a builder (a GUESS).

## 2026-12-28: a check's rest is no longer booked as tests (S2326)

- **Weighed**: a first attempt here. The minutes booked what of a check's run neither compiled, tested nor waited as `tests`, though `held` told it by step.
- **Taken**: `spend_by_rule` books a check's named steps as `checks: steps` and what no step holds as `checks: no step recorded`, by the run's own lines
  in the event log. A second in a call of another make target stays that target's.
- **Rejected**: `make task-time`'s categories changed with it. It still books such a rest to tests, as its own columns say, and no look reads it.
- **Reopens**: a row whose `tests` and whose `running tests` under `held` differ by over a minute with no background check in it (a GUESS).

## 2026-12-28: a hand-in reads no transcript for its line (S2351)

- **Weighed**: a first attempt here. S2321 made the hand-in's reading of the transcripts cheaper, and it was still a wait: 5.3 of a hand-in's 16.8
  billion instructions before that, for figures the sampler reads again some 13 minutes later (2,134 of 2,147 lines since 2026-12-21, S2344).
- **Taken**: `logged_as_task_finishes` in two steps. The hand-in writes the task, the time, the percentage and the account; the sampler's sweep
  writes the line whole 600 s on, with the `after` line from the same reading where the work has ended. The whole line says when it was
  written, and the four-hourly look at finished tasks counts a task by that, so none falls between two looks.
- **Rejected**: the whole line held back until the transcripts stand still. A close-out can go on for hours, and the task would show no figure till then.
- **Rejected**: a `Phase` line for what is left in the hand-in: a few small files read, and no transcript.
- **Reopens**: over 1 in 100 hand-in lines still not whole two hours on.

## 2026-12-28: where a task's tokens go, by price (S2536)

- **Weighed**: the log says what a turn was for, and not what stands in the context that turn pays for. The study followed each block to the end of its run.
- **Taken**: no rule changed. Of a builder's price 46% is new text written to the cache, 32% reading it again and 22% what the model writes; plan
  reviews are 15.7% of the day. S2544 to S2556, eight tasks, take the gaps: `measurements/2026-12-28/s2536-tokens/results.md`.
- **Rejected**: a 5-minute cache for builders. It saves 51.7 M of price on writes and loses 51.0 M in their long waits.
- **Reopens**: a new price list, or builders' waits of over 270 s down by half (a GUESS).

## 2026-12-28: a finished task's line is written by the sampler, from the pool's log (S2537)

- **Weighed**: a further attempt after S2351, not enough because other: it took the transcripts out of the hand-in and left the short line there,
  where a builder still waited on a record. The reader of the builders' steps refused it (builder-step-check-2026-12-28T163327Z).
- **Taken**: `logged_as_task_finishes`, changed in who writes: the sampler reads the pool's log at each sample and writes the line of every `done` and
  `withdrawn` row. Of the 1,537 lines from 2026-12-25 on, 1,531 have such a row within 120 s.
- **Taken**: the line's time is the row's, a few seconds before the hand-in's end. A turn made in between is in the `after` line.
- **Taken**: the move of the percentage is logged before the tasks' lines. A hand-in's line that said the new figure first kept that move out of the log.
- **Rejected**: the event log's `end` line as the source. It names the first task alone, and an already-built task writes none.
- **Reopens**: the trigger's case, over 1 in 100 hand-ins with no line; or a sampler down so long that its lines say `unknown` more than now and then.

## 2026-12-28: a call that only stopped waiting is no red (S2398)

- **Weighed**: five looks named `turns-after-a-red`. In their nine tasks 51 of 162 such turns followed the read bar's refusal, which S2538 had
  halved by then, and 20 followed a check or a review still going.
- **Taken**: `spend_by_rule`, in what counts as a failed call: one that says its check, its hand-in or its review goes on is none.
- **Rejected**: every exit 124 taken as a wait. A program stopped by its own `timeout` failed, and says nothing that goes on.
- **Reopens**: a look whose reader finds turns after a wait among those after a red, or a red that the count missed.

## 2026-12-28: the short reads that leave no transcript are in their hour (S2735)

- **Weighed**: a first attempt at this gap, which S2733 found and named. The two readers, of a message to the GM and of a fix, asked `claude -p` with
  `--no-session-persistence`, and an hour line is made from transcripts.
- **Taken**: `week_and_hours_logged`: each reply's own `modelUsage` is kept in `short-reads.jsonl` beside the log, and the hour lines count it as the
  source `short-reads`. Both readers ask through one function, which alone holds the flag, so a new reader is counted too.
- **Rejected**: the flag dropped, so that each read leaves a transcript: a file a read, and each would be taken for a session's.
- **Rejected**: a line in `usage.jsonl` for each read: every reader of the log would have to pass over them.
- **Rejected**: a guess for a read stopped at its time limit, which gives no reply: its tokens are unknown, and `make token-spend` says so.
- **Reopens**: the trigger's case, a read kept and in no hour, or a second file holding the flag.

## 2026-12-29: three tasks of one evening read turn by turn (S2770)

- **Weighed**: at the GM's word, the dearest task, the 90th percentile and the middle one, and each finding counted over the evening's 106.
- **Taken**: no rule changed. S2771 is filed: a builder that waits over five minutes writes its whole context again, 25% of the 90th-percentile task,
  some 5 to 10 M of price a day: `measurements/2026-12-29/s2770-three-tasks/results.md`.
- **Rejected**: an hour's cache for builders, which over the same calls would have cost 35.4 M against 25.4 M.
- **Reopens**: another evening whose dearest tasks are dear for a cause named nowhere in that file.

## 2026-12-29: a task handed in twice within minutes has both lines whole (S2649)

- **Weighed**: a further attempt after S2351 and S2537, not enough because a plain bug: the sweep looked at each task's last line alone, so a
  repair's hand-in 6 to 12 minutes on, before the next sweep, hid the first one's (S2535, S137, S131, and S2833 after S2537). **The cause**: the
  log was read by task where the rule speaks of hand-ins.
- **Taken**: `logged_as_task_finishes`, its words unchanged: the sweep makes whole every hand-in's line that no line says the parts of. The first of two
  gets no `after` line, since the second's whole holds that work.
- **Taken**: `make task-time-turns-and-tokens` ends with the count of hand-ins never written whole, which the looks at S2351 made by hand.
- **Rejected**: the looks' figure counted by task, not by hand-in. It would read 0 and leave the first hand-in with no figures.
- **Reopens**: the trigger's case, one hand-in over two hours old never written whole.

## 2026-12-29: a call's time runs from its own start (S2619)

- **Weighed**: a first attempt. A read sent in one message with a `make` was dated by the message, so its wait was booked as reading files:
  24 calls of S2421 that ran no `make` began over 10 s late.
- **Taken**: `spend_by_rule`: a call begins at its `PreToolUse` line's time, which the hook writes as the call is about to run.
- **Rejected**: the start taken from the earlier call's result in the transcript: it cannot tell a queued call from one run beside another.
- **Rejected**: the older lines written again, so figures for hours before this landing still read high.
- **Reopens**: a look's miss on any of the three figures of the S2619 trigger.
