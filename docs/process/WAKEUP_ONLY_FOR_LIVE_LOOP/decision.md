# WAKEUP_ONLY_FOR_LIVE_LOOP: a timed wakeup is set only by a live loop

## The decision

A `ScheduleWakeup` is refused unless it is a live `/loop`'s own, and a turn cannot end with a stray one pending: background work already wakes the session, so a fallback wakeup only outlives its purpose. Mechanical, with no escape. The GM, 2026-09-26. The record of his words: `specs/263-stale-wakeup-guard/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| **A TIMED WAKEUP CANNOT OUTLIVE ITS PURPOSE** (GM 2026-09-26: *"these kinds of things need to be mechanical. It needs to be literally impossible for them to do the wrong thing. Or else we will just end up doing the wrong thing a lot"*). A fallback `ScheduleWakeup` set while a background agent ran stayed pending after the work landed, so every turn ended with a session cron and the GM's tab showed the hourglass instead of waiting-for-you; the first remedy offered was a memory note, which is the kind of rule that gets broken. Measured: 123 transcripts on this host call `ScheduleWakeup`, none from `/loop` - every one a fallback, which the harness makes unnecessary by waking a session when background work finishes | `rust/guard/tree_rules/src/guards/wakeup_hooks.rs` `pretool` (PreToolUse, `ScheduleWakeup`): refused unless it is a LIVE loop's own wakeup (prompt `/loop <input>`; the transcript's latest loop event an invocation, not a `stop: true`), naming the alternatives (background work wakes the session; `agent-stall-hooks.sh` reports a stall; a reminder the GM asked for is `CronCreate`). `stop` (Stop): a pending cron whose prompt is a `ScheduleWakeup` call's in this transcript, outside a live loop, blocks EVERY turn end, naming `CronDelete <id>` - no once-only valve, because one call always satisfies it. A `CronCreate` reminder is never named: the payload cannot tell the two apart (`{id, schedule, recurring, prompt}`), the transcript can. No escape. `tests/hooks/test-wakeup-hooks.sh` (24 cases; each layer shown red with its rule deleted); `specs/263-stale-wakeup-guard/` |
