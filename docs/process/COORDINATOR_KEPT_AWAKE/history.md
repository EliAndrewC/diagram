## Old code still run: found by the GM, or said by the watchdog (2026-12-24)

- **Weighed**: the findings as they stood, against one that asks what code the live processes were started from.
- **Rejected**: as they stood: `develop` took staging's tool builder out on 2026-12-23, and the promotion runner's launcher, in a
  lane's tree still at 2026-12-21, started it for 11 hours more, 160 binaries. Every process lived and every branch moved.
- **Taken**: `stray_code_said`; and at the `staged` base the runners' launcher is the coordinator's tree's, never the lane's.
- **Weighed**: the lane's tree said whenever validation is off, against only once its launching scripts differ from `develop`'s.
- **Rejected**: whenever off: a tree just brought up to date would be said each hour, with nothing left to do about it.
- **Reopens**: old code found running before the watchdog says it, or a finding over a tree its owner was at work in.

## The watchdog off and nobody woken: its own guard (2026-12-24, the GM's ask of about 10:10 AM ET, in no task; the commit that adds this entry)

- **Weighed**: a service of the container, against the stall watchdog waking the session, against a second waiter of the session's
  own hooks.
- **Rejected**: a service: PID 1 is `tini`, with no service manager and no cron. The stall watchdog: it outlives the sessions, but
  has no way to begin a turn in one, and its owed line waits for the next prompt.
- **Taken**: `watchdog_guarded`.
- **Weighed**: the 3 minutes counted from any end of the watchdog, against after a wake from the session's last write.
- **Rejected**: from any end: of 569 gaps between a wake and the next start in the week to 2026-12-24, 109 passed 3 minutes and
  18 passed 10, each a turn whose end starts it.
- **Weighed**: a stop quiet until it is lifted, against quiet for a time it names.
- **Rejected**: until lifted: the stop of 2026-12-24 was that.
- **Weighed**: a restart as a stop and a start in one recipe, against the running watchdog replacing itself.
- **Rejected**: the recipe: a watchdog it started would wake no session, since a session is woken by what its own hook or
  background command waits on.
- **Reopens**: the watchdog down past 3 minutes with no line of the guard's, or lines said over a turn at work in the span of more
  than 5% of the last 50 landed tasks (GUESS; a bound, each such line taken as a task).

## The status line's faults: left to the GM's eye, or judged by the watchdog (2026-12-23, 511 T21)

- **Weighed**: the watchdog's findings as they stood, against the line's own fields judged beside them.
- **Rejected**: as they stood: on 2026-12-22 the line showed 14 builders on a count of nine, empty trees, validation at work while
  switched off and the queue growing for hours. Each finding asked whether a process lives, a log moves or an item is owed, and none
  compared the line with the settings, so the GM found it.
- **Taken**: `watchdog_idle_wake` says five faults of the line, each once, from the values the line prints.
- **Weighed**: a pool pause or a lane hold silencing them, against neither.
- **Rejected**: silencing them: a line that disagrees with the hold is the very fault the GM asked about.
- **Weighed**: the priorities judged from `make prioritize`'s list alone, against a mark of their own for a task the GM named.
- **Rejected**: the list alone: it held about 100 names on 2026-12-23, and a task's place there does not say who asked for it.
- **Reopens**: a fault of the line the GM finds before the watchdog says it, or one said over a line that was right.

## The watchdog down unsaid: started by the session alone, or from outside it too (2026-12-22, 502 T36)

- **Weighed**: the watchdog's start left to the coordinator's session, against the stall watchdog, which outlives every session,
  starting it and saying it was down.
- **Rejected**: the session alone: `watchdog.jsonl` holds no line from 2026-12-21T13:35Z to 2026-12-22T18:25Z, a promotion check
  past 100 minutes in that span, and nothing said so. The guards took the coordinator for a builder: they read
  `CLAUDE_CODE_CHILD_SESSION` from the hook's environment, where every session's hooks hold it.
- **Taken**: the variable read from the session's own process (`coordinator_alone`); a stand-in, the line and the status line's
  words once it is down 10 minutes while the lane runs (`watchdog_idle_wake`), the two figures the task line's.
- **Weighed**: the outside start a plain watchdog, against a stand-in that takes no owed line and gives its lock over.
- **Rejected**: a plain one: it wakes a session by ending under that session's hook, so started from outside it would take the
  lane's unread lines and wake nobody.
- **Weighed**: a recorded stop silencing the line, against the line naming the stop, nothing started over it.
- **Rejected**: silencing it: a stop forgotten while the lane runs is as silent as the outage (T36's plan review).
- **Reopens**: the watchdog down past 10 minutes while the lane ran, unsaid; or an idle coordinator that slept on a stand-in's line.

## The session on an old version: restarted by the GM, or by the runner at a quiet moment (2026-12-19, 494 T91)

- **Weighed**: an update waiting on the GM to restart the session, against the session restarting itself, against a process
  outside it making the restart, against a status line saying one is due and safe.
- **Rejected**: the GM's hand: he asked for the safe moment to be found for him (494 T91). The session itself: `claude respawn`
  ends its own caller. The status line alone: 494 T91 kept it for a loss that cannot be mended, and its throwaway sessions of
  2.1.353 showed none - conversation, flags, scheduled job and background shell kept, each restart 1.2 s; the watchdog ended and
  an attached terminal closed, each put back by one command.
- **Taken**: `restart_on_update`, its switch off until the GM has seen one go right. Not seen: a restart across two versions, or
  one over an agent, a workflow or a monitor, which is why any of the three holds it.
- **Weighed**: the restarted session's next turn left to the GM's message, against started by its start hook.
- **Rejected**: left: no turn began by itself in any of the throwaway restarts; an `asyncRewake` hook's exit 2 began one in 4 of 4.
- **Reopens**: a restart that cut work or lost something its start did not name, or one the session was never told of.

## The restart held while a terminal is attached (2026-12-21, 499 T25)

- **Weighed**: a restart that closes an attached terminal, put back by `claude attach`, against a restart held while one is
  attached.
- **Rejected**: the closed terminal: the GM, 2026-12-20, of a tab a watched restart closed: "I don't want that to happen in the
  future".
- **Taken**: a live `claude attach` client of the session holds `restart_on_update`. A throwaway session's client (2.1.353,
  2026-12-21) showed only in its argv, the job's state file saying nothing of it, so a client naming a name, or part of one, is
  counted as the session's; one naming another job's id is not.
- **Reopens**: a terminal closed by a restart all the same, or an attach that shows some other way.

## A filing put off: owed like any promise, or refused (2026-12-19, 494 T51)

- **Weighed**: a filing written to the owed list for later, against one refused there and held at the Stop.
- **Rejected**: owed for later: on 2026-12-19 the coordinator held three task filings from 01:45Z to 02:00Z for a running
  promotion check (owed #345, #347, #348), while builders' own filings moved `develop` three times under that check. The cost
  it waited out, a filing discarding a running check's green, is 489 T99's to mend, not the session's to wait on.
- **Taken**: `make owe`'s refusal and the Stop's hold, in `wait_for_conditions` (why.md).
- **Weighed**: refusing words that put a filing off (`file it`), against its command alone.
- **Rejected**: the words: owed #246, #285 and #291 say `filing` or `files` of steps that did wait.
- **Weighed**: the Stop passing whole while an agent that commits in the tree runs, against that agent's own paths alone.
- **Rejected**: whole: the coordinator's filings beside a running spec-cycle wait on nothing either (T51's plan review).
- **Reopens**: a filing held for a running check with neither rule firing, or the two escapes together past half the holds.

## A step waiting on a landing: the final message's words, or a wait on it (2026-12-18, 489 T54)

- **Weighed**: the session's next step left in its final message, against that Stop held until the landing is waited on.
- **Rejected**: left in words: 490 T54 landed at 13:49:48Z on 2026-12-18 and the session, its watchdog running, slept to the
  GM's message at about 14:24Z; the landing owed the lane nothing and the step stood only in the messages of 13:29Z and 13:35Z.
- **Taken**: the Stop's hold and `make owe`'s refusal of a landing in words, in `wait_for_conditions` (why.md). The words were
  fitted to that day and replayed over the 1,531 final messages of 2026-12-11 to 12-18: 11 read, each a step of the session's.
- **Weighed**: the watchdog waking on an owed item's date alone, against its condition too.
- **Rejected**: the date alone, its reading until then: an item whose wait gave up at its ceiling was due to the Stop and the
  prompt, and never to the watchdog.
- **Taken**: both in the watchdog's idle finding; the lane-wait's own step keeps the date alone, since the wait `make owe`
  starts wakes the session at the event and a second line there would wake it twice.
- **Reopens**: a landing the session slept past with its step in its last message, or `LANDING_OK` past half the holds.

## A recorded hold: a stall, or a deliberate stop (2026-12-17, 477 T750)

- **Weighed**: the wake layers asked under a recorded `make lane-hold`, against the hold read as a deliberate stop that
  silences what it stopped. Also weighed: a pool pause read the same way.
- **Rejected**: the wake layers under a hold. On 2026-12-17 the lane was held and the pool paused for the GM's wind-down, and
  `Lane::Stalled` held every Stop - "the lane has stalled ... start the watchdog" beside the hold's own HELD line - asking
  `LANE_WAIT_OK` each turn. The GM: "the stop hook itself does not have a way to detect the difference between something that
  has been deliberately stopped for a reason and is currently stopped correctly, versus something that is not functioning"
  (477 T750's line). Also rejected: the pause as such a stop. It stops handouts, not the lane (the GM, 2026-12-13: "Stop
  assigning new tasks to builders ... while the in-progress stuff promotes and validates its way to main"). So `pause_holds_wake`
  (477 T400) stands, as 477 T750's plan review ruled.
- **Taken**: `deliberate_stop` (477 T750). Under a hold no stall or lane-work hold is asked at the Stop, the watchdog finds no
  stall, and the heartbeat and frozen tier are written owing nothing. The owed dispatch and the owed list still hold. The
  stale-hold rule gives way to a reminder said once (`LANE_HOLD_RELEASED`).
- **Reopens**: a hold under which the lane broke for a reason of its own, unsaid until its release.

## A runner's supervisor that gives up: silent, or owed once (2026-12-14, 486 T12)

- **Weighed**: the supervisor's restarts read by no wake, against its gave-up line woken on.
- **Rejected**: read by no wake: 486 T12's line gives no reason beyond its asks, the dead-runner line quiet under the
  supervisor's lock so that a restart and a death line never both wake the session.
- **Taken**: the gave-up line read as owed once; no dead-runner line while the supervisor holds its lock (486 T12; why.md).
- **Reopens**: a gave-up line the session never saw.

## A wait that has just delivered: dead, or still running (2026-12-02, 470 T33; 2026-12-15, 477 T543)

- **Weighed**: a running wait read from `/proc` alone, against also a background launch of the session's with no notice yet.
- **Rejected**: `/proc` alone: the Stop read it after the wait exited and held a stop while its notice was on the way (470 T33).
- **Taken**: the launch counts (470 T33), only while its output was written within a minute, a GUESS (477 T543: a dead wait's
  record had held the Stop quiet).
- **Reopens**: a wake source the Stop passed that was not running.

## The watchdog's start: by the session, or by a hook (2026-12-13, 477 T488; 2026-12-14, 477 T515)

- **Weighed**: the session starting `make watchdog`, against a `SessionStart` hook and a `Stop` entry, one by its lock.
- **Rejected**: the session: it stood unstarted from 477 T398's landing to 2026-12-13 (477 T488), and down from 01:25Z on
  2026-12-14 while three builders hung (477 T515).
- **Taken**: the `SessionStart` start, for the coordinator's session alone (`coordinator_alone`), the watchdog named first in
  the Stop's block (477 T488), and a start at each Stop (477 T515).
- **Reopens**: a session with no watchdog running and work owed.

## One wake-up a session (2026-12-05, 468 T216; 2026-12-13, 477 T494; 2026-12-15, 477 T548)

- **Weighed**: a second `make lane-wait` of the tree started beside a running one, against refused at `PreToolUse`.
- **Rejected**: allowed: two ran on 2026-12-05 and the GM saw both in his task list (468 T216).
- **Taken**: `one_wake_up`, its escape `LANE_WAIT_OK` in the command (468 T216); a
  lane-wait refused beside a running watchdog too (477 T548).
- **Reopens**: a wait refused that was the session's only wake source.
- **Weighed**: a lane-wait beside the watchdog, against the watchdog stepping the wait itself and passing the Held and Stalled
  holds.
- **Rejected**: both: two wake-ups fired for one event and were restarted apart, and a dead lane-wait's record held the Stop
  quiet (477 T548).
- **Taken**: the watchdog passes the Held and Stalled holds (477 T494) and steps the wait, its lines a wake at once; the blocks
  name the watchdog alone (477 T548).
- **Reopens**: a lane line the watchdog stepped and the session never saw.

## What the watchdog wakes for: every finding, or only the session's work (2026-12-13, 477 T487; 2026-12-15, 477 T547, T558)

- **Weighed**: a wake on every finding or with none named, held trees left to the session, against freeing a self-mending
  tree, naming an orphan once and waking only with a finding.
- **Rejected**: the session restarting the watchdog for each finding: about 25% of its turns on 2026-12-14/15, mostly for
  trees that mended themselves (477 T547); a wake with no finding, twice on 2026-12-15 (477 T558).
- **Taken**: an orphan tree held 10 minutes, a GUESS, named (477 T487); a self-mending tree freed and the watch going on
  (477 T547); a wake only with its finding (477 T558).
- **Reopens**: a tree the watch freed that a builder still needed.

## A free tree the runner fills: the session woken at once, or past a bound (2026-12-20, 497 T16)

- **Weighed**: a wake at the first check that finds a free tree's pick, against one only once the lane's runner, where it hands the
  work out, has had the tree 10 minutes with no brief under way.
- **Rejected**: at once: on 2026-12-19 from about 19:46Z to 20:10Z it woke the session for four tasks the runner was briefing or
  briefed within about two minutes (495 T40, 495 T41, 497 T08, 489 T66), held only by the tree's ending builder.
- **Taken**: the bound, in `watchdog_idle_wake`, 10 minutes, a GUESS: in the week to 2026-12-20T08:20Z 538 of 844 gaps between two
  builders of one tree ended within it, and 85 of 94 wakes naming a pick were followed by a tree taken within it. The lane's line
  that a brief of the runner's was refused waits the same bound.
- **Reopens**: a tree that stood free past the bound with work ready and no wake, or such wakes again for trees the runner fills.

## The soft cap's pause: every Stop held, or the turn ended quietly (2026-12-20, 499 T23)

- **Weighed**: the Stop rules and the owed list's line holding under a soft cap's pause as under the GM's own, against both
  quiet while it stands.
- **Rejected**: holding: on 2026-12-20 from 16:48Z, `make pool-pause SOFT_CAP=1` standing and the session told to wind down,
  each Stop asked for `make watchdog` over an open batch and named the stalled lane (a `LANE_WAIT_OK` line each turn), and the
  owed list named the same due rows at each Stop and each prompt.
- **Taken**: under a soft cap's pause the lane rule is not asked, and a due item is named once, marked with the pause's time;
  both return when it lifts. The GM's own pause holds as before.
- **Reopens**: work owed under a soft cap's pause that no layer woke the session for once it lifted.

## Promotion with nothing in test: said late, or by the watchdog (2026-12-24, the GM's ask of about 1:35 PM ET, in no task; the commit that adds this entry)

- **Weighed**: the lane-wait's line for a frozen tier with a shorter bound, against a finding of the watchdog on a clock of its own.
- **Rejected**: the shorter bound: its clock began at the last snapshot's start, so any bound under a batch's 10 to 20 minutes
  speaks over a batch in test. Both: one freeze would wake the session twice.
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
