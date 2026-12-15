## Q1
answer: The Stop is held (unwoken_stop): the pause silences none of the Stop rules (pause_holds_wake), and an open owed item counts whether due or not, with no wait, watchdog, agent or background task running. The session should start the watchdog (make watchdog with run_in_background: true) before ending the turn. The alternative is a final-message line LANE_WAIT_OK naming the soft cap's set-down, recorded. That route is only stated for a stop with work standing, so the watchdog is the primary answer.
from: ident/why.md (unwoken_stop, pause_holds_wake), ident/CLAUDE.md

## Q2
answer: The Stop is held. owed_dispatch_stop holds whatever wait or watchdog runs, until a dispatch of the bundle is found in the transcript or event logs. LANE_WAIT_OK passes it only for a stop the GM asked for or the soft cap's set-down, so "will dispatch it after lunch" does not pass. A reason that passes would be that the GM asked for the stop, or that the soft cap's set-down is the cause. The session should dispatch the review the block names.
from: ident/why.md (owed_dispatch_stop), ident/CLAUDE.md (Escape)

## Q3
answer: With neither a watchdog nor a lane-wait running, the Stop is held. This is a stall (main unmoved an hour with work on the lane). In that case LANE_WAIT_OK passes only the GM's stop or the soft cap's set-down, so "the runners will wake me when it moves" is refused. A runner that has written nothing for the heartbeat's length will not write the line the claim counts on. With make watchdog running, any reason passes, because the watchdog wakes the session each ceiling.
from: ident/why.md (the escape paragraph), ident/CLAUDE.md

## Q4
answer: The guard refuses the second lane-wait (one_wake_up). A lane-wait beside the watchdog, which already steps the same wait, adds no wake source and doubles each wake. The advice is to leave the running watchdog. If the wait is wanted in its own right, put LANE_WAIT_OK="<why>" in the command and it passes.
from: ident/why.md (one_wake_up), ident/CLAUDE.md

## Q5
answer: Partly settled. The promise is read by a waiter that checks at its start. If the condition already held when it was made, the waiter wakes the session at once and does not wait. Here develop already holds T38's line, so the wake is immediate and the owed item is not left unwoken. The files do not say whether the foreground run itself is refused. That a wait-for runs in the background is NO_POLLING.waiter_backgrounded's, so a no-poll guard may object to the foreground run. I cannot tell more than that.
from: ident/why.md (wait_for_conditions)

## Q6
answer: Only partly settled. The files say no single layer sees every case. The lane's wait knows the lane alone, a Stop rule judges only at the end of a turn and only what it was written for, and a promise in words is read by no code. The pool's pause mechanics, the soft cap's lift among them, stay POOL_TREES_KEPT_BUSY's, while the duty to stay woken is this decision's. For the second part, an owed review is the batch's critical path: its gate runs beside the review, so a turn ending over it without the dispatch holds main. Its hold therefore applies whatever wait runs, whereas lane_wait_running is satisfied by any running wait or watchdog. The rest of the first reason (the discussion that split these out) I cannot tell.
from: ident/why.md

## Q7
answer: Partly settled. What was decided: pause_holds_wake. The pause stops handouts, not the duty to stay woken, so it silences none of the Stop rules, since a session under it may still work the GM's asks and owe the lane. What stays unheld: a session the GM stopped with nothing owed and the lane quiet is not held, and one he stopped with work standing passes by LANE_WAIT_OK naming his stop, recorded. The soft cap is treated alike in the escape: its set-down passes LANE_WAIT_OK even over an owed dispatch or a stall, as the GM's stop does. What showed the silencing wrong, I cannot tell from these files.
from: ident/why.md (pause_holds_wake, escape), ident/CLAUDE.md

## Q8
answer: cannot tell
from: ident/why.md, ident/CLAUDE.md (neither covers 461 D9's alternatives)

## Q9
answer: cannot tell what T548 overturned and why. Make lane-wait is not gone. The watchdog steps the lane-wait's own wait too, so the lane's lines need no second process. A lane-wait is still allowed beside it with LANE_WAIT_OK, and the lane_wait_running rule still names a lane-wait or the watchdog as the wake source.
from: ident/why.md (watchdog_idle_wake, one_wake_up)

## Q10
answer: The session's start and each Stop start the watchdog (autostart), its lock allowing only one. It therefore stands again after each wake or death with no remembered step. The need follows from the problem: a session that must remember to start it can forget, and then an end of turn with work owed leaves no wake. The whole decision is reopened by any of these triggers. One is a coordinator stop with work owed that no layer woke, found by the GM or a measurement. Another is LANE_WAIT_OK in the span of more than 10% of the last 50 landed tasks. The third is wakes that make watchdog-report judges incorrect in the span of more than 20% of the last 50 landed tasks.
from: ident/why.md (watchdog_idle_wake), ident/ident.json (triggers)
