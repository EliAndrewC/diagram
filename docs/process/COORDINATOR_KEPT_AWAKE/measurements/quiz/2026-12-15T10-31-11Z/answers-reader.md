## Q1
answer: The Stop is held by `unwoken_stop` (an open owed item, due or not, on a quiet lane, with no wait, watchdog, agent or background task running). The pause does not silence it (`pause_holds_wake`: the pool's pause silences no Stop rule nor the watchdog). The session should start the watchdog with `make watchdog` in the background (`run_in_background: true`) and then end its turn. A `LANE_WAIT_OK: <two words or more>` line would also pass, recorded, but starting the watchdog is the thing to do instead.
from: ident/CLAUDE.md; ident/why.md

## Q2
answer: The Stop is held. `owed_dispatch_stop` holds over an owed tier review or fix-up check that is undispatched, whatever runs, so the running watchdog does not pass it. "Will dispatch it after lunch" is not an accepted reason. The only reasons that pass are a stop the GM asked for, or the soft cap's set-down, since those are the two cases where the batch is meant to wait. Otherwise the session must dispatch the review the block names.
from: ident/CLAUDE.md; ident/why.md

## Q3
answer: With no watchdog or lane-wait running, `lane_wait_running` holds the Stop over the heartbeat stall (origin/main unmoved an hour with a batch open). The reason "the runners will wake me when it moves" does not pass. With neither a wait nor the watchdog running, only the GM's stop or the soft cap's set-down passes, because a runner that has written nothing for the heartbeat's length will not write the line that the claim counts on. If `make watchdog` is running, any reason passes the stall hold, because the watchdog wakes the session each ceiling. The reason still has to be two words or more and is recorded.
from: ident/why.md; ident/CLAUDE.md

## Q4
answer: The guard (`one_wake_up`) refuses the second `make lane-wait` at PreToolUse. A lane-wait beside the running watchdog adds no wake source and doubles each wake, because the watchdog already steps the lane's wait. The session should leave the watchdog running. If it has a real reason for a case no source names, it puts `LANE_WAIT_OK="<why>"` in the command, and that passes.
from: ident/CLAUDE.md; ident/why.md; ident/history.md

## Q5
answer: The waiter checks its condition at its start and exits at once if it already holds. `on-develop:483 T38` already holds, so it exits immediately and wakes the session at once, which then briefs 483 T38. This is the point of the design: a reading at the next Stop would wake nothing. `make owe WHEN=` starts such a waiter. The bundle says the waiter runs in the background, and that is `NO_POLLING.waiter_backgrounded`'s rule. It does not say what happens to a foreground run, so on that point I cannot tell.
from: ident/CLAUDE.md; ident/why.md; ident/history.md

## Q6
answer: `POOL_TREES_KEPT_BUSY` rules on a free pool tree and a READY task. The wake layers hold where no tree or queue figures: a quiet lane, an owed item, a promise made in words. No decision had recorded the lane rule either. The GM left the choice open (RN-188, 477 T399), and `COORDINATOR_KEPT_AWAKE` was taken as one decision for the layers. The owed review dispatch is its own rule because it is the batch's critical path. Its gate runs beside the review, so a turn that ends over it without the dispatch holds main. It is therefore held whatever wait runs, which `lane_wait_running` does not do, since that rule passes once a wait or the watchdog runs. Its escape is narrower: only a stop the GM asked for or the soft cap's set-down.
from: ident/history.md; ident/why.md

## Q7
answer: The soft cap's pause (from 2026-12-10T00:18Z) stood while the session still worked the GM's asks. All 78 coordinator Stops from 2026-12-12T05:13Z to 14:46Z passed as pool-paused before `unwoken_stop` was asked. The 14:31:23Z Stop over 477 T397's unwatched owe was among them. The decision (477 T400) was `pause_holds_wake`. The pause stops handouts and holds filings, but the wake layers (lane rule, `owed_dispatch_stop`, `unwoken_stop`) hold under it, and the watchdog reads no pause. What stays silenced is the pool rule and the hold rules. 468 T140's cost was the pool rule's, a Stop for each task filed while the run stood stopped. A soft-cap pause is not treated differently from the GM's own for holding the wake layers. The soft cap's set-down and the GM's stop are the two same-footing cases for the `LANE_WAIT_OK` escape over an owed dispatch or a stall. A session the GM stopped with nothing owed and a quiet lane is not held, and one he stopped with work standing passes by `LANE_WAIT_OK` naming his stop.
from: ident/history.md; ident/why.md

## Q8
answer: In 461 plan D9 two things were weighed. One was `make lane-wait` run in the background, exiting on a line the lane owes the session, against the Monitor tool watching the lane's log. The Monitor tool was rejected because it wakes once per output line and watches for at most 30 minutes. The other was a ceiling of the wait's own (`LANE_WAIT_MAX`) against none. The ceiling was rejected: it would be priced only if the platform ends a background command at a time limit, and it would be a wake FR-005 does not list. Each wake matters because a session that ends its turn is woken only by something it left running or by the GM's next message. What it owes then waits on the GM noticing. Also, each wake costs a turn of the session's whole context.
from: ident/history.md; ident/why.md

## Q9
answer: 477 T494 had the watchdog pass the Held and Stalled holds and step the lane-wait, but the lane-wait still ran beside the watchdog. 477 T548 overturned keeping both. Two wake-ups fired for one event and were restarted apart, and a dead lane-wait's record held the Stop quiet. It chose the watchdog alone: the blocks name the watchdog alone, and a lane-wait is refused beside a running watchdog. `make lane-wait` is not gone. The watchdog steps the wait itself, and a lane-wait is refused while one or the watchdog runs, unless `LANE_WAIT_OK="<why>"` is in the command.
from: ident/history.md; ident/CLAUDE.md

## Q10
answer: A `SessionStart` hook starts it for the coordinator's session alone (`coordinator_alone`), and a `Stop` entry starts it at each Stop, one at a time by its lock. So it stands again after each wake or death with no remembered step. It was needed because when the session was left to start it, the watchdog stood unstarted from 477 T398's landing until 2026-12-13 (477 T488), and was down from 01:25Z on 2026-12-14 while three builders hung (477 T515). The decision as a whole reopens on the triggers stated in `ident.json`. That file is not in the bundle, so I cannot give them. The entry's own Reopens is a session with no watchdog running and work owed.
from: ident/history.md; ident/why.md
