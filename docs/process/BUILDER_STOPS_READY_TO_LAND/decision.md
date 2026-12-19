# BUILDER_STOPS_READY_TO_LAND: a builder the session dispatched stops only when its task is ready to land

## The decision

A builder the coordinating session dispatched does not end its turn while its work is unfinished: while its task's plan section
has no current CLEAR verdict, while a found-and-left deferral in that section names no filed open task, or while a background
shell it launched itself still runs. Its `SubagentStop` is answered `decision: block` with what is owed, so it keeps working:
`make decide F= T=` and the review to dispatch, or the foreground wait on its own run. The last of these holds every agent, builder or
not: none ends its turn while a background shell of its own runs.

The two holds, both in `rust/guard/session/src/guards/builder_stop_hooks.rs`:

| hold | what it holds | where it stands | escape |
|---|---|---|---|
| the not-ready hold (feature 451 T84, 2026-11-21) | a builder whose brief names a started, open task, while `l7r-gate plan decided <root> <feature> <task>` refuses it: no current CLEAR verdict, or a deferral naming no filed open task | only at review-tier `builder` (464 T117): past it a builder writes no plan section and runs no `make decide`, so nothing is held (`BUILDER_PRE_REVIEW` sets the tier) | `STOP_OK="<reason>"` in the final message |
| the background hold (feature 464 T83, 2026-11-29) | any agent - a builder, an ad-hoc or defined agent, an agent's own helper (489 T78, 2026-12-19) - while a background shell it launched still runs (`builder_stop_hooks/background.rs`), naming `timeout 170 tail --pid=<pid> -f /dev/null` in the foreground, and the `kill` of a run that will never end | at every review tier; checked first | `BACKGROUND_STOP_OK="<reason>"` in the final message |

Both pass, recorded, a builder past `CONTEXT_CAP_TOKENS` (its handoff is its exit); the not-ready hold passes, recorded, a
spec-fidelity review the builder launched and whose notification has not come, and a gate that cannot answer within `ASK_LIMIT`
(a GUESS of 40 s). The not-ready hold never holds a defined agent, a builder's own helper or a
brief naming no task.

It is not `PLAN_REVIEWED_BEFORE_TICK`'s: `PLAN_REVIEWED_BEFORE_TICK.other_holds` rules this hold out of that decision, since it
refuses no tick or push and cites none (483 T40). The deferral form it reads is `PLAN_LINTED_BEFORE_REVIEW`'s.

## Its motivation

The not-ready hold: over the night of 2026-11-20/21 (29 tasks, 43 builders) about 16 builder reports asked the session to file a
task, and every plan review was left to it, each blocked review answered by a fresh builder re-reading a handoff; a builder can
dispatch its own review (measured 2026-11-21 from the session's subagent transcripts: 27 of 205 builders did, 35 calls, every one
launched, none refused), so nothing but the briefs stood in the way (451 T84).

The background hold: the GM, 2026-11-30 (`specs/464-develop-to-main-tier/request.md`, "The GM, 2026-11-29 (evening): the
develop-to-main promotion's time, and its low-hanging fruit"), asked why builders still stopped "waiting on its own background
work". Each such stop woke the coordinating session for nothing, and the run's notification woke the builder again; 464 T68 had
put the checks in the foreground by the brief alone. The 170 s wait it names is under the harness's 180 s move of a subagent's
foreground call to the background (measured 2026-11-29 over 400 subagent transcripts: 93 moves, every one at 180 s; the audit
entry `docs/process/audits/builder-background-stop.md`).

The background hold on every agent (489 T78): on 2026-12-18 a measure-reader's first command, a `find` piped into `head`, hung and was
moved to the background; the agent reported and ended at 15:26Z with it running, and showed "waiting on a shell command" until the
GM noticed at about 17:00Z. The hold had passed every agent but a builder. A hung run has no end to wait for, so the refusal names
its kill too; a command that hangs with its agent still at work is the coordinator's watchdog's
(`COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`).

Its label is `CONVENTION`: the holds' rules have no figure behind them, and `ASK_LIMIT` is a GUESS its code states.

## Its enforcement and self-assessment

Enforced by the guard, which cites this ident. Its self-assessment is its firings (`make guard-log GUARD=builder-stop-hooks`,
each event and escape), recorded by FR-013's route (481 plan D21) when it is first measured; no checklist yet.
