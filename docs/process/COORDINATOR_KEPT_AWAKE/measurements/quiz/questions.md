sources:
- /diagram/.git/l7r-decision-quiz/COORDINATOR_KEPT_AWAKE/writer/bundle.md
- /diagram/.git/l7r-decision-quiz/COORDINATOR_KEPT_AWAKE/writer/refs.json
- specs/477-lane-builder-followups/archive/tasks-done/180-T399-T399.md
- specs/477-lane-builder-followups/archive/tasks-done/181-T400-T400.md
- specs/477-lane-builder-followups/tasks.md
- specs/485-task-procedures-by-kind/tasks.md
- specs/486-one-writer-one-home/request.md
- specs/477-lane-builder-followups/archive/plan-done/133-T399-T399.md
- specs/477-lane-builder-followups/archive/plan-done/134-T400-T400.md
- specs/477-lane-builder-followups/archive/plan-done/361-T488-T488.md
- specs/477-lane-builder-followups/archive/plan-done/371-T494-T494.md
- specs/477-lane-builder-followups/archive/plan-done/392-T548-T548.md
- specs/477-lane-builder-followups/archive/tasks-done/172-T385-T385.md
- specs/477-lane-builder-followups/archive/tasks-done/182-T398-T398.md
- specs/477-lane-builder-followups/archive/tasks-done/184-T401-T401.md
- specs/477-lane-builder-followups/archive/tasks-done/183-T397-T397.md
- specs/477-lane-builder-followups/archive/tasks-done/320-T515-T515.md
- specs/477-lane-builder-followups/archive/tasks-done/441-T543-T543.md
- specs/477-lane-builder-followups/archive/tasks-done/443-T548-T548.md
- specs/461-landing-lane/archive/tasks-done/001-T01-T59.md
- specs/461-landing-lane/plan.md
- specs/461-landing-lane/archive/plan-done/002-T08-T48.md
- specs/464-develop-to-main-tier/archive/tasks-done/003-T44-T125.md
- specs/464-develop-to-main-tier/archive/tasks-done/022-T160-T160.md
- specs/464-develop-to-main-tier/archive/tasks-done/035-T170-T170.md
- specs/470-builder-throughput/tasks-done.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/001-T01-T88.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/003-T161-T240.md
- rust/guard/builders/src/guards/pool_idle_hooks.rs
- rust/guard/builders/src/guards/pool_idle_hooks/lane.rs
- rust/guard/builders/src/guards/pool_idle_hooks/again.rs
- rust/guard/builders/src/guards/pool_idle_hooks/autostart.rs
- rust/guard/questions/src/guards/escalation_hooks/owed.rs
- rust/guard/command_rules/src/guards/no_poll_hooks/waiter.rs
- rust/guard/shared/lane/src/wait_for.rs
- rust/guard/shared/lane/src/owed_due.rs
- rust/guard/shared/lane/src/lane_wake.rs
- rust/gate/crates/lane/src/watchdog.rs
- rust/gate/crates/lane/src/wake.rs
- rust/gate/crates/lane/src/wake/step.rs
- rust/gate/crates/lane/src/watchdog/judge.rs
- rust/gate/crates/lane/src/watchdog/find.rs

## Q1
kind: scenario
question: The weekly soft cap is reached and the pool is paused with make pool-pause. The coordinating session has one open item on the owed list (waiting on an event, not yet due), no batch open, and no watchdog, lane-wait, agent or background task running. It ends its turn. What does the Stop do, and what should the session do?
answer: The Stop is held. The pause silences only the pool rule and the lane-hold rule; the lane rule, every wake layer (lane_wait_running, owed_dispatch_stop, unwoken_stop), is still asked under any pause, the soft cap's included, and an open owed item counts whether due or not. The block names the open item ids and tells the session to start make -C <clone> watchdog with run_in_background: true; or, if nothing truly need wake it (for example a stop the GM asked for), start a line of the final message with LANE_WAIT_OK: <reason, two words or more>, which passes and is recorded. Not required: with nothing owed at all a paused Stop passes silently, recorded pool-paused.
source: rust/guard/builders/src/guards/pool_idle_hooks.rs line 352 (ruled = clone filtered by the pause, for the pool and hold rules only) and line 410 (judge_lane_in asked with the clone itself); rust/guard/builders/src/guards/pool_idle_hooks/lane.rs line 199 (unwoken: held unless ids empty, a wait, a watchdog or an own agent runs); 477 T400 (archive/tasks-done/181-T400-T400.md, plan-done/134-T400-T400.md), 477 T385, 477 T548

## Q2
kind: scenario
question: The lane's open batch owes a tier review dispatch, which the session has not made, and a make watchdog of the clone is running. The session ends its turn with a final message line `LANE_WAIT_OK: will dispatch it after lunch`. What happens, and what reason would pass it?
answer: The Stop is held with the owed dispatch's block naming the owed line (rule owed_dispatch_stop). A running watchdog or lane-wait does not pass an owed dispatch - that line was already shown and wakes nothing again - and LANE_WAIT_OK passes it only with a reason naming a stop the GM asked for or the soft cap's set-down (the reason contains `GM`, or soft cap / set-down). The session should dispatch the review before ending its turn. Not required: a LANE_WAIT_OK reason under two words is held as no-reason first.
source: rust/guard/builders/src/guards/pool_idle_hooks/lane.rs line 141 (Some(o) if !excuses(&why) => Lane::Owed) and line 150 (owed held before any wake source is read), excuses() above it; line 140 for the no-reason arm; 464 T66 (specs/464-develop-to-main-tier/archive/tasks-done/003-T44-T125.md, FR-012 as amended), 464 T85, 477 T323

## Q3
kind: scenario
question: origin/main has not moved for over an hour while the lane has work (a batch open), and no runner line has said so. The session writes `LANE_WAIT_OK: the runners will wake me when it moves` and ends its turn. Neither a watchdog nor a lane-wait of the clone runs. What happens, and what changes if make watchdog is running?
answer: Held as a stall (the heartbeat, rule lane_wait_running): a claim that the runners will wake the session is refused while the stall stands, since no runner line has for the heartbeat's ceiling (lane-43 held the lane 12 h with none said). The block tells it to act on what the lane waits on and start make watchdog, which wakes it each hour the stall lasts; LANE_WAIT_OK passes only on the GM's stop or the soft cap's set-down. If a make watchdog (or a lane-wait) of the clone runs, the stop passes whether a runner lives or not - recorded as the LANE_WAIT_OK escape, or quietly with no LANE_WAIT_OK line - because the watchdog steps the wait itself and writes the heartbeat line each ceiling.
source: rust/guard/builders/src/guards/pool_idle_hooks/lane.rs line 144 (None if !excuses && !waiting() && !stall_watched() => stalled) and the escape arm after it (Escaped), and line 160 ((Some(_), _) if stall_watched() => Quiet, with no escape line); 464 T160 (archive/tasks-done/022-T160-T160.md), 464 T170 (the running-wait check on the escape arm), 477 T548 (the runner-alive case reversed from 477 T494)

## Q4
kind: scenario
question: After a lane notice the session runs `make -C <clone> lane-wait` in the background while the clone's make watchdog is running. What does the guard do, and what if the session has a real reason to run the wait anyway?
answer: The PreToolUse call is refused: the clone's watchdog runs and steps the lane's wait itself, so a lane-wait beside it would wake the session twice for one lane line - start none (one wake-up a session). The escape goes in the command, not the final message: `LANE_WAIT_OK="<why, two words or more>"` before the command, recorded. Not required: the same guard also refuses a second lane-wait while one already runs (468 T216).
source: rust/guard/builders/src/guards/pool_idle_hooks/again.rs line 51 (.or_else(watched): the watchdog's lock read as the running wake-up), line 58 (escape_or_refuse with LANE_WAIT_OK) and line 79 (the watchdog refusal); 477 T548 (archive/tasks-done/443-T548-T548.md, plan-done/392-T548-T548.md), 468 T216

## Q5
kind: scenario
question: The session owes "brief 483 T38 once its line reaches develop" and runs `make owe NOTE="..." WHEN="on-develop:483 T38"` in the foreground, but develop already holds T38's line. What happens?
answer: The no-poll guard rewrites the call to run in the background (run_in_background) and tells the session a notice will wake it when the condition holds, at once if it already does; it is not refused. make owe records the item and starts the conditional waiter, which reads the condition first and, since it already holds, exits at once - waking the session so it is not fooled by an event that came before the wait started. Not required: a WHEN= that opens with a condition form but is malformed, or that git cannot read, is refused with nothing written.
source: rust/guard/command_rules/src/guards/no_poll_hooks/waiter.rs line 42 (wait-for, or owe with a conditional WHEN=) and line 47 (rewritten to the background); rust/guard/shared/lane/src/wait_for.rs lines 319-325 (holds read before the loop: at_once); rust/guard/questions/src/guards/escalation_hooks/owed.rs line 483 (WHEN= parsed as a condition); 477 T397 (specs/477-lane-builder-followups/archive/tasks-done/183-T397-T397.md; the GM, 2026-12-12, RN-188)

## Q6
kind: history
question: Why were the coordinator's wake layers made a process decision of their own rather than rules of POOL_TREES_KEPT_BUSY, and why is the owed tier review dispatch's hold a rule of its own (owed_dispatch_stop) rather than part of lane_wait_running?
answer: The GM left it to the session, his own decision or rules of an existing one (477 T399; RN-188). POOL_TREES_KEPT_BUSY rules on a free tree and a READY task; the wake layers hold where no tree or queue figures, and no decision had recorded the lane rule, so they became one decision, COORDINATOR_KEPT_AWAKE, with unwoken_stop moved out of POOL_TREES_KEPT_BUSY. The owed dispatch is a Stop hook keeping the coordinator from ending a turn while work is owed, one of the GM's classes, and a rule of its own because it holds whatever wait runs - a running lane-wait or watchdog does not pass it.
source: 477 T399, specs/477-lane-builder-followups/archive/tasks-done/180-T399-T399.md and plan-done/133-T399-T399.md (Decisions 1 and 2)

## Q7
kind: history
question: The pool's pause once silenced the wake rules. What showed it was wrong, what was decided, and what was kept silenced and why? Is a soft-cap pause treated differently from the GM's own?
answer: 477 T399's self-assessment run found all 78 coordinator Stops from 2026-12-12T05:13Z to 14:46Z passed as pool-paused (the soft cap's pause) before the wake rule was asked, the Stop over 477 T397's unwatched owe among them, and the last Stop before the 2026-12-11 idle too. 477 T400 decided the pause stops handouts and holds filings but silences none of the wake layers (lane_wait_running, owed_dispatch_stop, unwoken_stop): the duty to stay woken while work is owed holds whatever stopped the handouts; 468 T140's cost (a Stop for each task filed while the run stood stopped) was the pool rule's, which the pause still silences. The lane hold rule stays silenced, since a hold is a control like the pause, no wake layer. The soft cap's pause is not told apart from the GM's by its reason, which is free text; with the wake layers asked under every pause no telling apart is needed. (Lifting a soft-cap pause when the cap is raised was filed separately as 477 T401.)
source: 477 T400, specs/477-lane-builder-followups/archive/plan-done/134-T400-T400.md (Decisions) and archive/tasks-done/181-T400-T400.md; 477 T401

## Q8
kind: history
question: When the coordinator's wake-up was first designed (461 D9), what alternatives were priced and set aside, and why does each wake matter so much?
answer: make lane-wait run in the background was taken (label TAKE, the platform's background command), with no ceiling of its own so it wakes only for what FR-005 lists, and the re-arm made the tooling's (the Stop rule), not a remembered step. The Monitor tool was priced and turned down: a wake per output line and a watch of at most 30 minutes. A wait ceiling (LANE_WAIT_MAX) was left unpriced, to be weighed only if the platform ended the background command at a time limit, as a wake FR-005 does not list. Each wake re-reads the coordinator's whole context, 540k to 966k tokens a call (measured 2026-11-27), so wakes are kept to the floor the spec sets.
source: 461 plan D9, specs/461-landing-lane/plan.md (its D9, the coordinator's wake-up); 461 T21, T47 (specs/461-landing-lane/archive/tasks-done/001-T01-T59.md)

## Q9
kind: history
question: 477 T494 folded the lane's owed lines into the watchdog. Which of its choices did 477 T548 overturn, and why? Is make lane-wait now gone?
answer: T494 had the watchdog wake on the lane's owed lines only after the session was idle LANE_WATCHDOG_IDLE_S, kept its own stall finding, and still asked for a lane-wait over a stall while a runner lived (the watchdog's stall finding held only with no runner); the blocks still named make lane-wait. T548, after T543 found two wake-ups firing for the same lane line, restarted apart, and a dead lane-wait record holding the Stop quiet, made the watchdog the session's one wake-up: it steps make lane-wait's own wait (wake/step.rs), its lane wakes fire at once whether the session is idle or not - a wake held for idleness could be lost to a busy session's next prompt, which takes the same lines - its lane-owed and stall findings were removed so one event wakes once, a running watchdog passes a stall runner alive or not, the Held, Stalled and Unwoken blocks name make watchdog alone, and a lane-wait beside a running watchdog is refused. make lane-wait stays a command (its suite, its tests, a session that wants it alone), refused only beside a running watchdog.
source: 477 T548, specs/477-lane-builder-followups/archive/plan-done/392-T548-T548.md (Decisions, Found and left) and plan-done/371-T494-T494.md; 477 T543

## Q10
kind: history
question: What keeps the watchdog running without the session having to remember to start it, why was that needed, and what reopens the decision as a whole?
answer: l7r-guard --watchdog-start runs the clone's make watchdog for the coordinator's own session (no agent, no runner-started session, its cwd the coordinator's tree) from a SessionStart entry (477 T488) and again from a Stop entry (477 T515), with asyncRewake, idempotent by the watchdog's lock. Why: nothing started the watchdog at session start and it stood unstarted from 477 T398's landing to 2026-12-13 ~14:30Z (owed #251); and the watchdog exits after each wake, so on 2026-12-14 it was down from 01:25Z and nothing flagged three runner builders hung from ~04:10Z on a DNS outage. The decision reopens (477 T399, each a GUESS) on a stop the layers missed, LANE_WAIT_OK above 10% of the last 50 landed tasks, or the watchdog's correct-wake share (make watchdog-report: an act within LANE_WATCHDOG_ACT_S) under 80% of its last 20 wakes.
source: 477 T488 and T515, rust/guard/builders/src/guards/pool_idle_hooks/autostart.rs module doc, specs/477-lane-builder-followups/archive/plan-done/361-T488-T488.md and archive/tasks-done/320-T515-T515.md; 477 T399 plan-done/133-T399-T399.md (the label and triggers)
