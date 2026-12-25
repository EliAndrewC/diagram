## A longer queue said: by tasks ready, by tasks filed less closed, or not at all (2026-12-25, 527 T39)

- **Weighed**: the queue-growth fault of `watchdog_idle_wake` on the count of tasks ready to start, against tasks filed less tasks closed.
- **Rejected**: the ready count: it rises as finished work or a lifted hold frees what waited. At 2026-12-25T04:03Z it said 322 to 430
  over a span in which 37 tasks were filed and 61 closed.
- **Rejected**: filed less closed: over its nine notices' spans the net was -24 to 75 on some 1,100 to 1,240 open tasks, so
  a third more would have been said at none.
- **Taken**: neither; the fault is dropped. None of the nine (2026-12-24T05:13Z to 12-25T06:03Z; method: `watchdog.jsonl`, and the
  session's turn after each) led to an act on the queue: four led to a count that found nothing wrong, one of them to this task, and
  five to no look at all or a word that it was expected.
- **Reopens**: a flood of filed tasks that delays a priority of the GM's, with `priority-unmoved` silent.

## The compiler places compared: as each process was told, or as it uses them (2026-12-25, 527 T43)

- **Measurements**: eight wakes in seven hours of 2026-12-25 over one process at 8, the default, beside 27 to 50 that set nothing.
- **Weighed**: the variable's text, unset as a value of its own, against the count each process would use.
- **Rejected**: the text: a process that sets the default's number starves nobody. Under a lowered memory limit, which lowers only a
  count nobody set, the same 8 is a true split, and the count says so.
- **Taken**: `progress_judged` by the count used, the memory sampler, which starts no build, left out.
- **Reopens**: a split said that starves nobody, or a starved build with none said.

## Where the survey's behaviors belong (2026-12-25, 528 T50)

- **Weighed**: this decision, `POOL_TREES_KEPT_BUSY`, `NO_POLLING`, `GM_ESCALATIONS_FILTERED` and `STALLED_SESSION_MARKED`, for the lines
  that say a runner's declines, a fix-up or a repair nobody works, a run without progress, a command that stands still and work said to
  be under way, and for which lines wake the session.
- **Taken**: this one for all, by the same rule: each says that work is owed or stuck where nothing else would wake the session.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it says who hands work to a tree, not who hears that a repair is left. `NO_POLLING`: it rules how a
  wait is made. `GM_ESCALATIONS_FILTERED`: it weighs what a message asks of the GM; work said to be under way asks nothing.
  `STALLED_SESSION_MARKED`: it marks a session that stopped, not a command or a check under one that goes on.
- **Weighed**: a second watchdog refused as a rule of its own, against a part of `one_wake_up`.
- **Taken**: a part of it: both keep one wake-up a session, in one guard.
- **Reopens**: one of these alarms changed for a reason that leaves the session's wake as it was.

## A lane hold: every tier's alarms silent, or the held tier's alone (2026-12-24, in no task; the commit that adds this entry)

- **Weighed**: a hold silencing every stall but `promotion_idle`, against the alarms of the tier it holds alone.
- **Rejected**: every stall: the hold of 2026-12-22T19:24Z was for validation, and in the 54 hours after it promotion's runs of 43 to 119
  minutes and `develop` an hour unmoved were said by nothing.
- **Taken**: `deliberate_stop`, one reader for every alarm.
- **Weighed**: a tier field on the hold, against the tier read from what has run since.
- **Rejected**: the field: a hold already standing has none, and what runs under a hold is not held whatever its record says.
- **Weighed**: a slow run said past three times its median, against past 30 minutes too.
- **Rejected**: the median alone: 40 of those hours' 48 slow runs ended within 30 minutes, most of them green.
- **Weighed**: every priority of the GM's an hour unmoved said, against one a free tree could take (`watchdog_idle_wake`).
- **Rejected**: every one: 498 T32 was said on 2026-12-24 while its line stood only in the tree of the builder that filed it.
- **Reopens**: a stall of a tier that ran under a hold unsaid; or slow-run lines judged incorrect (`make watchdog-report`) in the span of
  more than 20% of the last 50 landed tasks (GUESS; a bound, each such line taken as a task).

## Old code still run: found by the GM, or said by the watchdog (2026-12-24, in no task; the commit that adds this entry)

- **Weighed**: the findings as they stood, against one that asks what code the live processes were started from.
- **Rejected**: as they stood: `develop` took staging's tool builder out on 2026-12-23, and the promotion runner's launcher, in a lane's
  tree still at 2026-12-21, started it for 11 hours more, 160 binaries (that commit's message, which does not say what they were read from).
  Every process lived and every branch moved.
- **Taken**: `stray_code_said`; and at the `staged` base the runners' launcher is the coordinator's tree's, never the lane's.
- **Weighed**: the lane's tree said whenever validation is off, against only once its launching scripts differ from `develop`'s.
- **Rejected**: whenever off: a tree just brought up to date would be said each hour, with nothing left to do about it.
- **Reopens**: old code found running before the watchdog says it, or a finding over a tree its owner was at work in.

## The watchdog off and nobody woken: its own guard (2026-12-24, the GM's ask of about 10:10 AM ET, in no task; the commit that adds this entry)

- **Weighed**: a service of the container, against the stall watchdog waking the session, against a second waiter of the session's
  own hooks.
- **Rejected**: a service: PID 1 is `tini`, with no service manager and no cron. The stall watchdog: it outlives the sessions, but has no
  way to begin a turn in one, and its owed line waits for the next prompt.
- **Taken**: `watchdog_guarded`.
- **Weighed**: the 3 minutes counted from any end of the watchdog, against after a wake from the session's last write.
- **Rejected**: from any end: of 569 gaps between a wake and the next start in the week to 2026-12-24, 109 passed 3 minutes and 18 passed
  10, each a turn whose end starts it.
- **Weighed**: a stop quiet until it is lifted, against quiet for a time it names.
- **Rejected**: until lifted: the stop of 2026-12-24, made to take up new code, was that, and left the watchdog off until the GM asked.
- **Weighed**: a restart as a stop and a start in one recipe, against the running watchdog replacing itself.
- **Rejected**: the recipe: a watchdog it started would wake no session, since a session is woken by what its own hook or background command
  waits on.
- **Reopens**: the watchdog down past 3 minutes with no line of the guard's, or lines said over a turn at work in the span of more than 5%
  of the last 50 landed tasks (GUESS; a bound, each such line taken as a task).

## The status line's faults: left to the GM's eye, or judged by the watchdog (2026-12-23, 511 T21)

- **Weighed**: the watchdog's findings as they stood, against the line's own fields judged beside them.
- **Rejected**: as they stood: on 2026-12-22 the line showed 14 builders on a count of nine, empty trees, validation at work while switched
  off and the queue growing for hours. Each finding asked whether a process lives, a log moves or an item is owed, and none compared the
  line with the settings, so the GM found it.
- **Taken**: `watchdog_idle_wake` says five faults of the line, each once, from the values the line prints.
- **Weighed**: a pool pause or a lane hold silencing them, against neither.
- **Rejected**: silencing them: a line that disagrees with the hold is the very fault the GM asked about.
- **Weighed**: the priorities judged from `make prioritize`'s list alone, against a mark of their own for a task the GM named.
- **Rejected**: the list alone: it held about 100 names on 2026-12-23, and a task's place there does not say who asked for it.
- **Reopens**: a fault of the line the GM finds before the watchdog says it, or one said over a line that was right.

## The watchdog down unsaid: started by the session alone, or from outside it too (2026-12-22, 502 T36)

- **Weighed**: the watchdog's start left to the coordinator's session, against the stall watchdog, which outlives every session,
  starting it and saying it was down.
- **Rejected**: the session alone: `watchdog.jsonl` holds no line from 2026-12-21T13:35Z to 2026-12-22T18:25Z, a promotion check past 100
  minutes in that span, and nothing said so. The guards took the coordinator for a builder: they read `CLAUDE_CODE_CHILD_SESSION` from the
  hook's environment, where every session's hooks hold it.
- **Taken**: the variable read from the session's own process (`coordinator_alone`); a stand-in, the line and the status line's
  words once it is down 10 minutes while the lane runs (`watchdog_idle_wake`), the two figures the task line's.
- **Weighed**: the outside start a plain watchdog, against a stand-in that takes no owed line and gives its lock over.
- **Rejected**: a plain one: it wakes a session by ending under that session's hook, so started from outside it would take the lane's unread
  lines and wake nobody.
- **Weighed**: a recorded stop silencing the line, against the line naming the stop, nothing started over it.
- **Rejected**: silencing it: a stop forgotten while the lane runs is as silent as the outage (T36's plan review).
- **Reopens**: the watchdog down past 10 minutes while the lane ran, unsaid; or an idle coordinator that slept on a stand-in's line.

## The session on an old version: restarted by the GM, or by the runner at a quiet moment (2026-12-19, 494 T91)

- **Weighed**: an update waiting on the GM to restart the session, against the session restarting itself, against a process
  outside it making the restart, against a status line saying one is due and safe.
- **Rejected**: the GM's hand: he asked for the safe moment to be found for him (494 T91). The session itself: `claude respawn` ends its own
  caller. The status line alone: 494 T91 kept it for a loss that cannot be mended, and its throwaway sessions of 2.1.353 showed none -
  conversation, flags, scheduled job and background shell kept, each restart 1.2 s; the watchdog ended and an attached terminal closed, each
  put back by one command.
- **Taken**: `restart_on_update`, its switch off until the GM has seen one go right. Not seen: a restart across two versions, or
  one over an agent, a workflow or a monitor, which is why any of the three holds it.
- **Weighed**: the restarted session's next turn left to the GM's message, against started by its start hook.
- **Rejected**: left: no turn began by itself in any of the throwaway restarts; an `asyncRewake` hook's exit 2 began one in 4 of 4.
- **Reopens**: a restart that cut work or lost something its start did not name, or one the session was never told of.

## The restart held while a terminal is attached (2026-12-21, 499 T25)

- **Weighed**: a restart that closes an attached terminal, put back by `claude attach`, against a restart held while one is
  attached.
- **Rejected**: the closed terminal: a tab that a watched restart closed on 2026-12-20, which the GM ruled out for good (499 T25).
- **Taken**: a live `claude attach` client of the session holds `restart_on_update`. A throwaway session's client (2.1.353,
  2026-12-21) showed only in its argv, the job's state file saying nothing of it, so a client naming a name, or part of one, is
  counted as the session's; one naming another job's id is not.
- **Reopens**: a terminal closed by a restart all the same, or an attach that shows some other way.

## A filing put off: owed like any promise, or refused (2026-12-19, 494 T51)

- **Weighed**: a filing written to the owed list for later, against one refused there and held at the Stop.
- **Rejected**: owed for later: on 2026-12-19 the coordinator held three task filings from 01:45Z to 02:00Z for a running promotion check
  (owed #345, #347, #348), while builders' own filings moved `develop` three times under that check. The cost it waited out, a filing
  discarding a running check's green, is 489 T99's to mend, not the session's to wait on.
- **Taken**: `make owe`'s refusal and the Stop's hold, in `wait_for_conditions` (why.md).
- **Weighed**: refusing words that put a filing off (`file it`), against its command alone.
- **Rejected**: the words: owed #246, #285 and #291 say `filing` or `files` of steps that did wait.
- **Weighed**: the Stop passing whole while an agent that commits in the tree runs, against that agent's own paths alone.
- **Rejected**: whole: the coordinator's filings beside a running spec-cycle wait on nothing either (T51's plan review).
- **Reopens**: a filing held for a running check with neither rule firing, or the two escapes together in the span of more than 10% of the
  last 50 landed tasks (GUESS; a bound, each such line taken as a task).

## A free tree the runner fills: the session woken at once, or past a bound (2026-12-20, 497 T16)

- **Weighed**: a wake at the first check that finds a free tree's pick, against one only once the lane's runner, where it hands the
  work out, has had the tree 10 minutes with no brief under way.
- **Rejected**: at once: on 2026-12-19 from about 19:46Z to 20:10Z it woke the session for four tasks the runner was briefing or briefed
  within about two minutes (495 T40, 495 T41, 497 T08, 489 T66), held only by the tree's ending builder.
- **Taken**: the bound, in `watchdog_idle_wake`, 10 minutes, a GUESS: in the week to 2026-12-20T08:20Z 538 of 844 gaps between two
  builders of one tree ended within it, and 85 of 94 wakes naming a pick were followed by a tree taken within it. The lane's line
  that a brief of the runner's was refused waits the same bound.
- **Reopens**: a tree that stood free past the bound with work ready and no wake, or such wakes again for trees the runner fills.

## The soft cap's pause: every Stop held, or the turn ended quietly (2026-12-20, 499 T23)

- **Weighed**: the Stop rules and the owed list's line holding under a soft cap's pause as under the GM's own, against both
  quiet while it stands.
- **Rejected**: holding: on 2026-12-20 from 16:48Z, `make pool-pause SOFT_CAP=1` standing and the session told to wind down, each Stop asked
  for `make watchdog` over an open batch and named the stalled lane (a `LANE_WAIT_OK` line each turn), and the owed list named the same due
  rows at each Stop and each prompt.
- **Taken**: under a soft cap's pause the lane rule is not asked, and a due item is named once, marked with the pause's time;
  both return when it lifts. The GM's own pause holds as before.
- **Reopens**: work owed under a soft cap's pause that no layer woke the session for once it lifted.

## Promotion with nothing in test: said late, or by the watchdog (2026-12-24, the GM's ask of about 1:35 PM ET, in no task; the commit that adds this entry)

- **Weighed**: the lane-wait's line for a frozen tier with a shorter bound, against a finding of the watchdog on a clock of its own.
- **Rejected**: the shorter bound: its clock began at the last snapshot's start, so any bound under a batch's 10 to 20 minutes speaks over a
  batch in test. Both: one freeze would wake the session twice.
- **Taken**: `promotion_idle`; the lane-wait's line is gone.
- **Weighed**: a lane hold silencing it, as `deliberate_stop` silences the stalls, against naming the hold only where it stopped the tier.
- **Rejected**: silencing it: the hold of 2026-12-22 stopped validation alone and silenced promotion's alarm for two days.
- **Reopens**: a freeze the GM finds before the line, or the line over a batch in test.

## A research place empty with work waiting (2026-12-24, the GM's ask of 3:46 PM ET, in no task; the commit that adds this entry)

- **Weighed**: a count of its own beside `research-trees`, against that knob; and the ranking of `make builder-next` asked, against a reading
  of the open tasks alone.
- **Rejected**: a second count: `make page-session` refuses past the first, so the two could disagree. The ranking: 52 s a call, for a look
  made each minute.
- **Taken**: `research_idle`, with the runner's own hand-out.
- **Reopens**: a research place the GM finds empty before the line, or a line naming work that could not start.

## Notices that led to no act (2026-12-24, the GM's word that the coordinating session is too talkative; in no task, the commits that add this entry)

- **Weighed**: each notice of the day kept as it stood, narrowed, or taken out.
- **Taken**: a light tree is said by its count, not by the tree that has stood longest. The watchdog named light10, the tenth
  tree of a count of nine, 12 times or more on 2026-12-24, at 1,811 to 2,877 minutes, while the runner filled the others. Light trees changed
  hands 713 times on 12-23 and 12-24, and stood over an hour with none taken three times, all on 12-23.
- **Taken**: a priority is said only where nothing in motion explains its wait: not where it is handed in and not ejected, nor
  where a task a builder works on holds its files or is what it waits for. 16 findings on 2026-12-24, of tasks in those states.
- **Taken**: the line of a hold the GM placed, once a day (`deliberate_stop`): 590 times in the session on 2026-12-24.
- **Rejected**: these taken out whole: each still finds a fault that nothing else says.
- **Reopens**: light work ready and untaken that the GM finds first, or a priority explained by a task that was itself stuck.

## The line `UNFILED_OK`, and what a running filing is (2026-12-24, the GM; as above)

- **Weighed**: the escape as a line of the message, or as a command. The GM asked at 2:35 PM ET whether a line on
  every message was a fault; his words stand in the message of the commit that adds this entry.
- **Taken**: `make stop-pass`, which passes one hold's lines and stands in no message. 555 of the day's 620 final messages held the line.
- **Taken**: a filing is also seen in a script that makes one and in a detached make standing in the tree.
- **Rejected**: any background job passing the hold: jobs ran on 2026-12-24 while two rulings stood on no branch.
- **Reopens**: a filing under way that the hold does not see.

## The watchdog's heavy reads made by a child (2026-12-24, the GM's memory brief, in no task; the commit that adds this entry)

- **Measurements**: on copies of the live logs the watchdog peaked at 317 MB in a check, a ranking holding every feature's text and two
  reads parsing both logs. By children it stood at 28 MB for 7 minutes, its largest child at 131 MB, for no more CPU (one pair of runs).
- **Weighed**: each read folded line by line in the watchdog itself, or made by a child, which gives all back by ending.
- **Rejected**: the folds: a second copy of the ranking or the status line could disagree with the first.
- **Taken**: `l7r-gate lane watchdog ask <what>`. A read that fails 3 times in a row (GUESS) is a finding, hourly.
- **Reopens**: the watchdog over 60 MB in `mem-samples`, or a `read-failed` wake over a child that would have answered.

## A promotion's red already dealt with (2026-12-16 and 2026-12-21, 477 T617, 501 T07; placed by S88)

- **Weighed**: a red said until something is ejected or a repair filed, or not said once a task or a ruling names it or a later snapshot runs.
- **Rejected**: the first alone: check-3479's went on waking the session after its repair and its ruling were on record (501 T07).
- **Taken**: `lane_stall_said`, with that limit; its other two clocks are 477 T617's.
- **Reopens**: a red nobody dealt with, unsaid because a task or ruling only mentioned its snapshot.
