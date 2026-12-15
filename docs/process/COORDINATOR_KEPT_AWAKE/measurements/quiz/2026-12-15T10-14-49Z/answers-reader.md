## Q1
answer: The Stop is held. The pause (soft cap included) silences none of the wake rules (pause_holds_wake). The owed item is open, and every open item counts whether due or not (unwoken_stop). Nothing runs as a wake source, so the Stop holds. The session should start the watchdog (make watchdog, run_in_background: true). The other way out is a final-message line "LANE_WAIT_OK: <reason naming the soft cap's set-down>", which passes and is recorded.
from: ident/why.md (unwoken_stop, pause_holds_wake), ident/CLAUDE.md, ident/history.md

## Q2
answer: The Stop is held. owed_dispatch_stop holds whatever wait or watchdog runs, until a dispatch of the bundle is seen in this session's transcript or the event logs. "After lunch" does not pass it. LANE_WAIT_OK passes only for a stop the GM asked for or the soft cap's set-down, the two cases where the batch is meant to wait. Otherwise the session must dispatch the review the block names.
from: ident/why.md (owed_dispatch_stop, The escape), ident/CLAUDE.md

## Q3
answer: With neither a watchdog nor a lane-wait running, the Stop is held, because this is a stall (main unmoved an hour with work on the lane). The reason does not pass. Without a running wait or watchdog the escape passes only the GM's stop or the soft cap's set-down. The claim that the runners will wake the session is not counted, since a runner that has written nothing for the heartbeat's length will not write that line. With make watchdog running, any reason passes, because the watchdog steps the wait and wakes the session each ceiling.
from: ident/why.md (The escape, lane_wait_running), ident/history.md (A stall under a running wait)

## Q4
answer: one_wake_up refuses the second lane-wait at PreToolUse, because the watchdog already steps the same wait. A second wake-up adds no wake source and doubles each wake. If the session has a real reason, it puts LANE_WAIT_OK="<why>" in the command, which passes the refusal. For a wait wanted in its own right, that is the only escape. The default is to leave the running one.
from: ident/why.md (one_wake_up), ident/CLAUDE.md, ident/history.md

## Q5
answer: The waiter checks its condition at its start. When the condition already holds, it exits at once, so the session is woken immediately and does not sit waiting. The condition read at the Stop or by make owe was the first design, and it was rejected for this very case (T38 and T39 already on develop). Whether a foreground run is refused is not settled by these files. They say only that running it in the background is NO_POLLING.waiter_backgrounded's rule. I cannot tell what the guard does with the foreground invocation.
from: ident/why.md (wait_for_conditions), ident/history.md (A promise kept by a waiter)

## Q6
answer: POOL_TREES_KEPT_BUSY rules on a free pool tree and a READY task. The wake layers hold where no tree or queue figures: a quiet lane, an owed item, a promise made in words. No decision had recorded the lane rule either. So they were made COORDINATOR_KEPT_AWAKE, the GM's layers as RN-188 lists them, which can change without changing the other. The owed review dispatch's hold is its own rule because the review is the batch's critical path (its gate runs beside the review). A turn that ends over it without the dispatch holds main. So the Stop is held whatever wait runs, until a dispatch is seen. lane_wait_running is passed once a wait or the watchdog runs, and its escape is wider. Its escape is narrower: only the GM's stop or the soft cap's set-down.
from: ident/history.md (The wake layers' record, An owed review dispatch), ident/why.md

## Q7
answer: What showed it wrong: the soft cap's pause (from 2026-12-10) stood while the session still worked the GM's asks. All 78 coordinator Stops from 2026-12-12T05:13Z to 14:46Z passed as pool-paused before unwoken_stop was asked. That included the 14:31:23Z Stop over 477 T397's unwatched owe. Decided: pause_holds_wake. The pause stops handouts and holds filings, but the wake layers (lane_wait_running, owed_dispatch_stop, unwoken_stop) hold under it. What stays silenced: the pool and hold rules. 468 T140's cost (about 10 forced turns of the whole context) was the pool rule's, a Stop for each task filed while the run stood stopped. The soft-cap pause and the GM's are not treated differently by this rule. In both, the wake layers hold. A session the GM stopped with nothing owed and the lane quiet is not held, and one stopped with work standing passes by LANE_WAIT_OK naming his stop. The soft cap's set-down is likewise one of the two cases the escape passes for an owed dispatch or a stall.
from: ident/history.md (The pool's pause), ident/why.md (pause_holds_wake)

## Q8
answer: Two alternatives were priced and set aside. The Monitor tool watching the lane's log was rejected for a wake per output line and a watch of at most 30 minutes. A ceiling of the wait's own (LANE_WAIT_MAX) was rejected. It was priced only if the platform ends a background command at a time limit, and it would be a wake FR-005 does not list. The taken design was a backgrounded make lane-wait with no ceiling. Each wake matters because a session that ends its turn is woken only by something it left running or by the GM's next message. Whatever it owes waits on the GM noticing for as long as he is away. A wake also costs a turn of the session's whole context.
from: ident/history.md (The lane's wake), ident/why.md

## Q9
answer: 477 T494 had the watchdog pass the Held and Stalled holds and step the wait, and had a lane-wait run beside the watchdog. 477 T548 overturned running both: two wake-ups fired for one event and were restarted apart. A dead lane-wait's record also held the Stop quiet. After T548 the blocks name the watchdog alone. A lane-wait is refused beside a running watchdog or another wait, with LANE_WAIT_OK="<why>" in the command as the escape. make lane-wait is not gone. The watchdog steps the wait itself, and its lines wake the session at once.
from: ident/history.md (One wake-up a session, A second wait), ident/why.md

## Q10
answer: A SessionStart hook starts make watchdog, and a Stop entry starts it at each Stop, one by its lock. So it stands again after each wake or death with no remembered step. It was needed because the session starting it itself failed. It stood unstarted from 477 T398's landing to 2026-12-13 (T488), and was down from 01:25Z on 2026-12-14 while three builders hung (T515). The reopen trigger recorded for that decision is a session with no watchdog running and work owed. The files record no single trigger for reopening the whole COORDINATOR_KEPT_AWAKE decision beyond the per-entry Reopens. The layers' record reopens on a rule here that cannot be changed without changing POOL_TREES_KEPT_BUSY too.
from: ident/history.md (The watchdog's start, The wake layers' record), ident/why.md
