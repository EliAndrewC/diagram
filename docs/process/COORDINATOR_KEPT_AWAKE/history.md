## The lane's wake: a background wait or the Monitor tool; its start held at the Stop (2026-11-27, 461 T20, T21)

- **Weighed**: `make lane-wait` in the background, exiting on a line the lane owes the session, against the Monitor tool
  watching the lane's log (461 plan D9).
- **Rejected**: the Monitor tool: a wake per output line, and a watch of at most 30 minutes (461 plan D9).
- **Taken**: the wait, `lane_wait_running` (why.md; 461 T20), and the pool-idle Stop's hold (461 T21; from
  461 T64 a hand-in whose runner never started counts).
- **Weighed**: a ceiling of the wait's own (`LANE_WAIT_MAX`), against none.
- **Rejected**: the ceiling, a wake FR-005 does not list, priced only if the platform ends a background command (461 plan D9).
- **Taken**: no ceiling (why.md).
- **Reopens**: a line the lane owed that woke the session over a minute late, or a background wait the platform ended early
  (`docs/process/audits/lane-wake.md`'s falsifier).

## The stall and the heartbeat (2026-11-28, 461 T107, T120; 2026-11-30, 464 T160, T170; 2026-12-04, 468 T145)

- **Weighed**: the runners' lines alone, against a stall's line of the wait's own and the Stop held while `origin/main` has not
  moved in `LANE_HEARTBEAT_S` with work on the lane.
- **Rejected**: the runners' lines alone: batch 461-4's gate hung 4 h 51 min on 2026-11-28, its runner alive and its log silent
  (461 T107), and lane-43 held the lane 12 h, 12:26Z 2026-11-30 to 00:56Z 2026-12-01, no runner's line said (464 T160).
- **Taken**: the stall's line (461 T107; 45 minutes, a GUESS, 1.6 times the slowest honest attempt of 28.5, as `wake.rs`'s
  `STALL_S` records from the lane's 15 `run` lines of 2026-11-28) and the heartbeat (464 T160; an hour, a GUESS, the period of
  the hourly cron it replaced, as `lane_wake/heartbeat.rs`'s `HEARTBEAT_S` records), in `lane_wait_running`; a `LANE_WAIT_OK`
  over a stall passing only the GM's stop or the soft cap's set-down, as 464 T160 built it (its module doc; its line names no
  escape).
- **Reopens**: a stall the heartbeat held where the lane was working, or one it missed.
- **Weighed**: a `LANE_WAIT_OK` over a stall held to the GM's stop or the soft cap's set-down whatever runs, against any reason.
- **Rejected**: held whatever runs: it told the session to start a wait already running (464 T170, the tier review of lane-45's
  finding f80).
- **Taken**: any reason passes while a wait, or since 477 T494 the watchdog, runs.
- **Reopens**: a stall a passed stop left unseen.
- **Weighed**: counting the stall from main's last move, against from the later of it and the oldest waiting work's arrival.
- **Rejected**: main's move alone: the line woke the session 742 minutes after main moved, minutes after a hand-in arrived over
  a main idle overnight because nothing was handed in (468 T145).
- **Taken**: the later of the two; a batch still forming wakes no one (468 T145).
- **Reopens**: a stall the arrival clock reported late.
- **Weighed**: the stall's 45 minutes over a batch awaiting its fix-up builder, against a longer bound of its own.
- **Taken**: `LANE_FIXUP_STALL_S`, 3 hours, a GUESS with no fix-up time yet measured; FR-005's stall bound never fires on a
  batch waiting for its fix-up (461 T120).
- **Reopens**: a fix-up builder's own time past the bound, or a dead one the bound found late.

## An owed review dispatch: passed by a running wait, or held whatever runs (2026-11-29, 464 T66)

- **Weighed**: an owed tier review or fix-up check passed once a wait runs, against held until its bundle is dispatched.
- **Rejected**: passed by a running wait: the review runs beside the gate and is the batch's critical path, 5 to 18 minutes a
  batch on lane-17 to lane-24 (464 T66, as `lane_wake/owed.rs` records it); FR-012 as amended asks the owed review to reach the
  session at once. That a running wait would not repeat the line is unexplained in either source.
- **Taken**: `owed_dispatch_stop`, its escape only for the GM's stop or the soft cap's set-down (464 FR-012 as amended
  2026-11-29).
- **Reopens**: a dispatch made that the rule did not see, or a batch that waited on an owed review past a stop it passed.

## An owed review's dispatch: this session's transcript, or the event logs too (2026-11-29, 464 T85)

- **Weighed**: the dispatch read from this session's transcript alone, against also from a durable mark, the event log's Agent
  line naming the bundle.
- **Rejected**: the transcript alone: a review dispatched before a resume or in another session read as not made, the Stop held
  until the reply was recorded or `LANE_WAIT_OK` named the GM (464 T85).
- **Taken**: a dispatch in the event logs, any session's or agent's, counts (464 T85); the transcript read back only to the owed
  line's time is 477 T323's speed-up, no change of what counts.
- **Reopens**: a dispatch in another session or before a resume that the rule did not see.

## The owed list's wake: any open item or a due one; which wake sources count (2026-12-12, 477 T385)

- **Weighed**: the Stop held over a due owed item only, against over every open item.
- **Rejected**: due only: owed #234, over which the session sat idle from about 12:50Z on 2026-12-11 to about 04:40Z the next
  day (RN-188; about 15 hours by 477 T385's brief), waited on 477 T384's line reaching `develop`, an event the guard's due
  reading never calls due (477 T385's plan).
- **Taken**: every open item, `unwoken_stop` (why.md); the live list held 25 open items of 235 lines that day (477 T385's plan).
- **Weighed**: any agent or background task of the session as a wake source for every lane rule, against for this rule alone.
- **Rejected**: every lane rule: loosening the older rules was no part of 477 T385 (477 T385's plan).
- **Taken**: for `unwoken_stop` alone (why.md).
- **Weighed**: a scheduled wakeup or a cron read as a wake source, against not.
- **Rejected**: reading them: a `ScheduleWakeup` is refused outside a live `/loop`, a cron is rare, and reading the transcript's
  cron calls would cost a reading of its own (477 T385's plan, its Decision, departing from 477 T385's line, which
  counted a scheduled wakeup; no ruling records the change).
- **Taken**: not read; `LANE_WAIT_OK` passes such a Stop, recorded. The rule stood down under the pool's pause, as the lane rule
  did (468 T140's about 10 forced turns), until 477 T400.
- **Reopens**: a stop with work owed and nothing running that this rule passed outside a pause, or `LANE_WAIT_OK` past
  `ident.json`'s bound.
- **Measurements**:
  - `measurements/results/2026-12-12T14-52-43Z/` - the pool-idle guard's firings by event and case (477 T399): no
    `LANE_WAIT_OK` in the last 50 landed tasks, under this entry's Reopens.

## The wake layers' record: rules of POOL_TREES_KEPT_BUSY, or a decision of their own (2026-12-12, 477 T399)

- **Weighed**: the layers in `POOL_TREES_KEPT_BUSY`, where 477 T385 put `unwoken_stop`, against a decision of their own; the GM
  left the choice open (RN-188, 477 T399).
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it rules on a free pool tree and a READY task, and the wake layers hold where no tree or
  queue figures - a quiet lane, an owed item, a promise in words; no decision had recorded the lane rule (477 T385's plan).
- **Taken**: `COORDINATOR_KEPT_AWAKE`, its rules the four layers 477 T399 names, plus the owed review dispatch's hold, a Stop
  rule of its own because it holds whatever wait runs (464 T66).
- **Reopens**: a rule here that cannot be changed without changing `POOL_TREES_KEPT_BUSY` too.

## A promise kept by a waiter, and a watchdog that wakes only an idle session (2026-12-12, 477 T397, T398)

- **Weighed**: a `WHEN=` condition named by the Stop or `make owe` once it holds (477 T397's first design), against a
  background waiter exiting when it holds, at once if it does.
- **Rejected**: the naming: on 2026-12-12 the session owed a brief of 483 T38 and T39 once
  their lines reached `develop`, which already held them, and the GM found no queue and no builders (477 T397); a reading at
  the next Stop wakes nothing while the session sits stopped. The GM's redesign, RN-188.
- **Taken**: the waiter, `wait_for_conditions` (477 T397): four forms, a poll of 15 s and a ceiling of 90 minutes, both GUESS,
  the ceiling the no-poll guard's on a file wait.
- **Weighed**: a watchdog waking the session every few minutes, against one checking each minute and waking on a condition
  held once the session is idle.
- **Rejected**: a wake every check: the GM ruled it out (477 T398's line, from 477's
  `request/01-2026-12-08-a-task-s-box-ticks-when-it.md`).
- **Taken**: `watchdog_idle_wake` (477 T398): a check each 60 s and an idle of 60 s, GUESS, the idle within the 30 s to two
  minutes the GM gave in that request file; each wake recorded and judged correct where the session acted within 10 minutes
  (GUESS), `make watchdog-report` printing the share.
- **Reopens**: incorrect wakes past `ident.json`'s bound, or a stop with work owed that neither caught.

## The pool's pause: silences the wake layers, or stops handouts alone (2026-12-12, 477 T400)

- **Weighed**: the pause (468 T140) silencing the pool, lane and hold rules, against the pool and hold rules alone, the wake
  layers asked under it.
- **Rejected**: silencing the wake layers: the soft cap's pause (2026-12-10T00:18Z) stood while the session still worked the
  GM's asks, and all 78 coordinator Stops from 2026-12-12T05:13Z to 14:46Z passed as pool-paused before `unwoken_stop` was
  asked, the 14:31:23Z Stop over 477 T397's unwatched owe among them (477 T399's measurements/). 468 T140's cost was the pool
  rule's, a Stop for each task filed while the run stood stopped.
- **Taken**: `pause_holds_wake`: the pause stops handouts and holds filings; the wake
  layers hold under it (why.md); the watchdog reads no pause, as 477 T400's line asks of 477 T398's watchdog.
- **Reopens**: `LANE_WAIT_OK` under a pause past `ident.json`'s bound, or a GM stop the wake layers woke.

## A hold gone stale: the Stop alone, or a wake (2026-11-28, 461 T152)

- **Weighed**: a hold named only at the Stop, against the wait also waking once a hold has grown stale over waiting work.
- **Rejected**: the Stop alone: the Stop rule and the prompt's line reach the coordinator only when it takes a turn, so a hold
  forgotten right after a landing by hand, younger than the bound at that turn's Stop, leaves hand-ins waiting with nothing to
  wake the session (461 T152's plan D16, the plan review's first ruling).
- **Taken**: one line a hold once it reaches `LANE_HOLD_STALE_S`'s bound, 30 minutes, a GUESS (why.md), with a batch
  open or a hand-in waiting (461 T152, its plan review); no death or unserved line under a hold.
- **Reopens**: a hand-in left waiting under a forgotten hold that no line named.

## A runner's supervisor that gives up: silent, or owed once (2026-12-14, 486 T12)

- **Weighed**: the supervisor's restarts read by no wake, against its gave-up line woken on.
- **Rejected**: read by no wake: 486 T12's line gives no reason beyond its asks, the dead-runner line quiet under the
  supervisor's lock so that a restart and a death line never both wake the session.
- **Taken**: the gave-up line read as owed once; no dead-runner line while the supervisor holds its lock (486 T12; why.md).
- **Reopens**: a gave-up line the session never saw.

## Lines that owe nothing: a wake each, or carried to the next (2026-12-03, 468 T129, 477 T486, T546)

- **Weighed**: every owed line a wake, against one asking no act - a batch landed, main fast-forwarded, a heartbeat while the
  log moves - summed up ahead of the next that does.
- **Rejected**: a wake each: five in 14 minutes after the morning report of 2026-12-03, each a full turn (468 T129); about 15%
  of the coordinator's turns on 2026-12-14/15 were wakes answered with nothing to do (477 T546).
- **Taken**: the informational line (468 T129), narrowed to the lines the session owes an act (477 T486, T546).
- **Reopens**: an act the session owed that a line marked informational hid.

## Wakes from outside the lane's log: an owed item come due, a pick offered (2026-12-04, 470 T114, 468 T184, T185)

- **Weighed**: the wait waking on the lane's lines alone, against also on an owed item come due and on work offered with the
  pool idle.
- **Rejected**: the lane's lines alone: the run stalled 11 hours on 2026-12-04 (470 T114) and 2.5 hours on 2026-12-05 (468 T184)
  with the wait running and nothing waking the session.
- **Taken**: each said once as the wait's own line, with no new Stop block (470 T114); a pick once it has stood 10 minutes with
  no builder in flight, a GUESS (468 T184).
- **Weighed**: a wake on the top pick alone, against on any task newly offerable, one ranked below a standing pick too.
- **Rejected**: the top pick alone: a wait armed with pick X standing never woke when a task ranked below X became offerable,
  though `make builder-next` would hand it to a second free tree (468 T185, the tier review of lane-190's finding f248).
- **Taken**: any name new to the pick or the next since the wait started (468 T185).
- **Reopens**: a wake at a hand-in for a pick the session was about to brief, or a stall neither caught.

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

## The waiter's conditions: as built (2026-12-13, 477 T440)

- **Weighed**: a `ref:` condition's ref cut at its first slash, against kept whole.
- **Rejected**: cut: `make wait-for` refused its own documented `ref:refs/heads/develop <commit>` form twice on 2026-12-12
  (477 T440).
- **Taken**: the ref kept whole, each form its message names tested.
- **Reopens**: a form the message names that the waiter refuses.

## A session the lane's runner started: the coordinator, or passed (2026-12-02, 468 T78)

- **Weighed**: a session the lane's runner starts read as the coordinator, against passed by an environment marker.
- **Rejected**: read as the coordinator: its first prompt took the lane's unread owed lines, and
  the pool-idle Stop held its Stop, as no `agent_id` passed (468 T78).
- **Taken**: the marker, `coordinator_alone` (468 T78; why.md).
- **Reopens**: a runner-started session held by a Stop rule, or a coordinator passed as one.

## A dead runner, an unserved hand-in: after a grace, said once (2026-11-27, 461 T20, T56)

- **Weighed**: a runner called dead once no runner holds the lock over an open batch, against after a grace.
- **Rejected**: at once: a runner a hand-in is still starting would be called dead (`wake.rs`'s module doc).
- **Taken**: `LANE_DEAD_GRACE_S`, 30 s, a GUESS past a start's `START_WAIT_S` (5 s) and a short rebuild of the lane tree's
  `l7r-gate` (461 T51), as `wake.rs`'s `DEAD_GRACE_S` records (461 T20).
- **Reopens**: a live runner called dead, or a dead one said late.
- **Weighed**: the wait calling only an open batch with no runner dead, against also saying a waiting hand-in no runner serves.
- **Taken**: the hand-in said once, `"why": "runner"`, from phase 2's base (461 T56; why.md).
- **Reopens**: a hand-in left unserved that no line named.

## A drained lane: the wait blocking on, or a wake (2026-12-06, 468 T275)

- **Weighed**: the wait blocking while the lane is idle with nothing owed, against waking once a drain.
- **Rejected**: blocking on: lane-228 to lane-230 landed by 08:55Z on 2026-12-06 and the wait still waited at 13:19Z, 4.4 h, the
  session never woken to report or move on (468 T275).
- **Taken**: the drained wake, once a drain (468 T275).
- **Reopens**: a drain the session never heard of, or a wake for one it already knew.

## Appended reds: a wake each, or held a window (2026-12-02, 468 T45)

- **Weighed**: a wake for each red appended to a fix-up, against an unread one held a window for another.
- **Rejected**: a wake each: after 468 T37's hold each attempt still woke the session twice at its gate's end, 7 to 23 s apart,
  on lane-72 and lane-73 (2026-12-01) and lane-84 and lane-85 (2026-12-02), as `wake.rs`'s `SETTLE_S` records (468 T45).
- **Taken**: `LANE_APPEND_SETTLE_S`, 30 s, a GUESS taking each pair as one, counted from the oldest held (468 T45).
- **Reopens**: an appended red the session heard of too late to amend its repair, or a pair the window split.

## A runner stopped on an error: the wait blind to it, or a wake (2026-11-29, 464 T67)

- **Weighed**: the wait blind to a runner's stop whose owed line a prompt showed first, against waking on that stop.
- **Rejected**: blind: a prompt moves the same mark, and the stop line tells the death, so nothing else would come; lane-24's
  runner stopped at 21:45Z on 2026-11-29 and the wait blocked on (464 T67).
- **Taken**: a runner stopped on an error wakes the wait (464 T67); an idle, a `make lane-stop` or a hold's end is the lane's
  own stop, owing no act, and is quiet (`wake.rs`'s `error_stops`).
- **Reopens**: a runner's error stop the session never heard of, or a wake for a stop it made itself.
