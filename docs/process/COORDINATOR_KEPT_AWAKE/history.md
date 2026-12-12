## The lane's wake: a backgrounded wait, or the Monitor tool; its start remembered, or held at the Stop (2026-11-27, 461 T20, T21)

- **Weighed**: `make lane-wait`, run with `run_in_background: true` and exiting on a line the lane owes the session, against the
  Monitor tool watching the lane's log (461 plan D9).
- **Rejected**: the Monitor tool: a wake per output line, and a watch of at most 30 minutes (461 plan D9).
- **Taken**: the wait, `lane_wait_running`, with no ceiling of its own, so it wakes only for FR-005's lines (461 T20); and the
  pool-idle Stop holding the main session while a batch is open or a hand-in waits and no wait runs, the re-arm the tooling's,
  not a remembered step (461 T21; from 461 T64 a hand-in whose runner never started counts).
- **Weighed**: a ceiling of the wait's own (`LANE_WAIT_MAX`), against none.
- **Rejected**: the ceiling, priced only if the platform ends a background command at a time limit; it would be a wake FR-005
  does not list (461 plan D9).
- **Reopens**: a line the lane owed that woke the session more than a minute late, or a background wait the platform ended
  early (`docs/process/audits/lane-wake.md`'s falsifier).

## A lane silent for hours: left to the runners' lines, or a heartbeat at the Stop (2026-11-30, 461 T107, 464 T160)

- **Weighed**: waking the session only on the runners' lines, against the wait writing a stall's line itself and the Stop
  holding while `origin/main` has not moved in `LANE_HEARTBEAT_S` with work on the lane.
- **Rejected**: the runners' lines alone: batch 461-4's gate hung 4 h 51 min on 2026-11-28 with its runner alive and its log
  silent (461 T107), and lane-43 held the lane 12 h, 12:26Z 2026-11-30 to 00:56Z 2026-12-01, with no runner's line said (464
  T160).
- **Taken**: the stall's line (461 T107) and the heartbeat (464 T160), part of `lane_wait_running`; a `LANE_WAIT_OK` over a stall
  passes only a stop the GM asked for or the soft cap's set-down (464 T170), the hour a GUESS.
- **Reopens**: a stall the heartbeat held where the lane was working, or one it missed.

## An owed review dispatch: passed by a running wait, or held whatever runs (2026-11-29, 464 T66)

- **Weighed**: an owed tier review or fix-up check passed like the lane's other holds once a wait runs, against held until this
  session dispatches its bundle, a wait running or not.
- **Rejected**: passed by a running wait: the `owed` line naming the review was already shown and wakes nothing again, while
  the batch's critical path waits on the dispatch (464 T66).
- **Taken**: `owed_dispatch_stop`, its escape only for a stop the GM asked for or the soft cap's set-down (464 FR-012 as amended
  2026-11-29); from 464 T85 a dispatch in the event logs, any session's or agent's, counts, and from 477 T323 the transcript is
  read back only to the owed line's time.
- **Reopens**: a dispatch made that the rule did not see, or a batch that waited on an owed review past a stop it passed.

## The owed list's wake: the Stop held over any open item or only a due one; which wake sources count (2026-12-12, 477 T385)

- **Weighed**: holding the Stop over a due owed item only, against over every open item, due or waiting on an event.
- **Rejected**: due only: owed #234, the item over which the session sat idle from about 12:50Z on 2026-12-11 to about 04:40Z the
  next day (RN-188; about 15 hours by 477 T385's brief), waited on 477 T384's line reaching `develop`, an event the guard's due
  reading never calls due (477 T385's plan).
- **Taken**: every open item, `unwoken_stop`, for the reason why.md gives; the live list held 25 open items of 235 lines that
  day (477 T385's plan).
- **Weighed**: any agent or background task of the session counting as a wake source for every lane rule, against for this rule
  alone.
- **Rejected**: every lane rule: loosening the older rules was no part of 477 T385 (477 T385's plan).
- **Weighed**: reading a scheduled wakeup or a cron as a wake source, against not.
- **Rejected**: reading them: a `ScheduleWakeup` is refused outside a live `/loop`, a cron is rare, and reading the transcript's
  cron calls would cost a reading of its own (477 T385's plan).
- **Taken**: not read; `LANE_WAIT_OK` passes such a Stop, recorded. The rule stands down under the pool's pause, as the lane rule
  does, since 468 T140 measured about 10 forced turns of the whole context from rules that held the Stop under one.
- **Reopens**: a coordinator stop with work owed and nothing running that this rule passed outside a pause, or `LANE_WAIT_OK`
  in the span of more than 10% of the last 50 landed tasks (`make guard-log GUARD=pool-idle`; a share and window GUESS).
- **Measurements**:
  - `measurements/results/2026-12-12T14-52-43Z/` - the pool-idle guard's firings since 2026-11-27 by event and case (477 T399):
    `lane-unwatched` 108 and `lane-stalled` 32 holds, `LANE_WAIT_OK` 918 escapes, `owed-unwoken` none. In the span of the last
    50 landed tasks (from 2026-12-09T22:45:37Z) no `LANE_WAIT_OK`, so 0 of 50 tasks with one, under this entry's Reopens; but 196
    Stops there passed under the pool's pause, and since 477 T385 reached `develop` (05:13:31Z 2026-12-12) all 78 coordinator
    Stops passed under the soft cap's pause before `unwoken_stop` was asked - the last Stop before the 2026-12-11 idle
    (12:55:37Z) and the one at 14:31:23Z on 2026-12-12, over the owe 477 T397 records, among them.

## The wake layers' record: rules of POOL_TREES_KEPT_BUSY, or a decision of their own (2026-12-12, 477 T399)

- **Weighed**: keeping `unwoken_stop` in `POOL_TREES_KEPT_BUSY`, where 477 T385 wrote it as the ident the pool-idle Stop already
  cited, and adding the other layers there, against one decision for the four layers; the GM left the choice open (RN-188, 477
  T399).
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it rules on a free pool tree and a READY task, and the wake layers hold where no tree or
  queue figures - a quiet lane, an owed item, a promise made in words; no decision had recorded the lane rule (477 T385's plan).
- **Taken**: `COORDINATOR_KEPT_AWAKE`, its rules the GM's layers as RN-188 lists them, with the owed review dispatch's hold
  among the Stop rules; `unwoken_stop` moved here and `pool_idle_hooks.rs` re-cited.
- **Reopens**: a rule here that cannot be changed without changing `POOL_TREES_KEPT_BUSY` too.

## A promise kept by a waiter, and a watchdog that wakes only an idle session (2026-12-12, 477 T397, T398)

- **Weighed**: an owed item's `WHEN=` condition read by the Stop or `make owe`, which name an item whose condition already holds
  (477 T397's first design), against a waiter run in the background that exits the moment its condition holds, at once if it
  already does.
- **Rejected**: the condition named at the Stop or by `make owe`: on 2026-12-12 the session owed a brief of 483 T38 and T39 once
  their lines reached `develop` while `develop` already held them, and the GM found no queue and no builders (477 T397); a
  reading at the next Stop wakes nothing while the session sits stopped. The GM's redesign, RN-188.
- **Taken**: the waiter, `wait_for_conditions`, its code 477 T397's, still to come.
- **Weighed**: a watchdog that wakes the session every few minutes, against one that checks every minute and wakes only when a
  condition holds and the session has been inactive a minute.
- **Rejected**: a wake every check: a new turn every few minutes, inefficient by the GM's ruling, and a wake for work already
  begun (477 T398).
- **Taken**: `watchdog_idle_wake`, its knobs a minute each, GUESS, its code 477 T398's, still to come; each wake recorded and
  judged correct or not.
- **Reopens**: the watchdog's correct-wake share under 80% of its last 20 wakes (a GUESS, set once it runs), or a stop with work
  owed that neither caught.

## The pool's pause: silences the wake layers, or stops handouts alone (2026-12-12, 477 T400)

- **Weighed**: the pause (468 T140) silencing the pool, lane and hold rules, against it silencing the pool and hold rules alone,
  the lane rule - `lane_wait_running`, `owed_dispatch_stop`, `unwoken_stop` - asked under it.
- **Rejected**: silencing the wake layers: the soft cap's pause (2026-12-10T00:18Z) stood while the session still worked the
  GM's asks, and all 78 coordinator Stops from 2026-12-12T05:13Z to 14:46Z passed as pool-paused before `unwoken_stop` was
  asked, the 14:31:23Z Stop over 477 T397's unwatched owe among them (477 T399's measurements/). 468 T140's cost was the pool
  rule's, a Stop for each task filed while the run stood stopped.
- **Taken**: the pause stops handouts and holds filings; the wake layers hold under it. A session the GM stopped with nothing
  owed and the lane quiet is not held; with work standing, `LANE_WAIT_OK` naming his stop passes it, recorded.
- **Reopens**: `LANE_WAIT_OK` under a pause in more than 10% of a pause's Stops (a GUESS), or a GM stop the wake layers woke.
