A timed wakeup is set only by a live loop

- `outside_loop_refused`: a `ScheduleWakeup` call with no live `/loop` is refused. Instead: end the turn, since background work wakes
  the session when it finishes and a stalled agent is reported by the agent-stall guard; a reminder the GM asked for is
  `CronCreate`'s.
- `fallback_in_loop_refused`: in a live loop a call passes only with the loop's own prompt, `/loop <input>` (or `/loop` alone, or
  `<<autonomous-loop-dynamic>>`). Any other prompt is refused: re-arm with the loop's prompt.
- `live_loop_read`: a loop is live while the transcript's latest loop event is an invocation, the `/loop` command or the `loop` skill,
  and not a `ScheduleWakeup` with `stop: true`.
- `ending_passes`: a call with `stop: true` always passes, its transcript readable or not.
- `stale_blocks_turn_end`: a turn cannot end while a wakeup is pending that is no live loop's own. Every turn end is refused, not the
  first alone, naming each one's `CronDelete <id>`: run it.
- `reminder_never_named`: a `CronCreate` reminder neither holds a turn end nor is named.
- `unreadable_split`: where the transcript cannot be read, the call is refused and the turn end passes.
- `not_json_passes`: a hook input that is not JSON is nothing to judge, and passes.
- `turn_end_reads_gain`: a turn end with no cron pending reads no transcript; any other read takes only what the transcript gained
  since the last.
- `no_escape`: no token opens any of these. A case that seems to need one goes to the round arbiter: `make arbiter-ask SUBJECT=<id>
  WHY="<the case>"`.
