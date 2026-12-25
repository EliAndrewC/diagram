A session set a `ScheduleWakeup` as a fallback while a background agent ran. The agent reported, the work landed, and the wakeup
stayed pending, so every later turn ended with a session cron and the GM's terminal tab showed the hourglass in place of
waiting-for-you. The GM ruled that it had to be impossible to do wrong. So one layer refuses the wakeup before it exists, and a second
holds the turn end for one that came to exist some other way: before the guard, or in a loop that has since stopped.

## The call

- `outside_loop_refused`: the tool's own contract is `/loop` alone, and the harness wakes a session when its background work finishes,
  so a wakeup outside a loop guards nothing. The line is drawn at every call outside a loop, with no case let through, because 123
  transcripts on the host called the tool when the rule was made and none of them came from a `/loop`. It judges `ScheduleWakeup`
  alone; a cron made by `CronCreate` is not read at the call.
- `fallback_in_loop_refused`: a fallback set inside a loop is the same timer, riding on the loop. The line is the prompt because a
  loop's wakeup, measured, carries its input after `/loop `. `<<autonomous-loop-dynamic>>` passes because the
  research behind the guard counts it as a loop's own prompt, though the loop measured there did not carry it. `/loop` alone has passed
  since the guard's first version, and no source says why. Of a prompt in the first form the guard does not ask that the input is the running
  loop's; no source says why it stops there.
- `live_loop_read`: a loop once run is not a loop live, so the latest event decides and not the presence of one. A loop abandoned
  without `stop: true` stays live, and that is accepted: its wakeup is the loop going on, and it fires and re-enters the loop instead of
  lingering.
- `ending_passes`: ending a loop is what clears a wakeup, so nothing may stand in its way.

## The turn end

- `stale_blocks_turn_end`: one `CronDelete` always satisfies the refusal, so it needs no valve that lets a second turn end through. A
  pending cron is a wakeup when its prompt is that of a `ScheduleWakeup` call in this session's transcript: the turn end's input gives
  a cron's id, schedule, recurrence and prompt, and not the tool that made it. A session that goes on in the background has a transcript
  of its own, and that one is read; a wakeup set in another transcript is therefore not recognized.
- `reminder_never_named`: a reminder is the GM's own request. Its prompt matches no `ScheduleWakeup` call, which is what keeps it out.
  The code falls short in one case: it takes the prompt of every `ScheduleWakeup` call, a refused one too, so a reminder made by
  `CronCreate` with the words of a call the guard had just refused is named as a wakeup and holds every turn end. Until that is mended,
  give the reminder other words.
- `turn_end_reads_gain`: the transcript of a long session runs to hundreds of megabytes, and read whole it held the turn end for
  seconds. Only a pending cron can be a stale wakeup, so with none there is nothing to read; and a transcript only grows, so what its
  ended lines said is kept, with the place they end, in `wakeup-seen/` of the guard log's directory. A transcript that is another file, or shorter than
  that place, is read from its start; a last line not yet ended is read for this answer and not kept. The call reads the same way.

## Both

- `unreadable_split`: the call is known to be a `ScheduleWakeup`, so one that cannot be shown to be a live loop's is refused.
  At the turn end the transcript is all that tells a wakeup from a reminder, and a refusal
  without it could hold the GM's own reminder. Instead of the refused call: end the turn, as outside a loop. Only a
  transcript line that can name a wakeup or a loop is parsed. Of those, one that is not JSON is skipped, and one that is JSON and no
  entry makes the transcript unreadable; no source says why the line is drawn between the two.
- `not_json_passes`: every other guard reads such an input as nothing to judge, and no real call has been recorded sending one.
- `no_escape`: each use of a wakeup outside a loop already has its own way: the harness's wake for background work, the agent-stall
  guard for a stalled agent, `CronCreate` for a reminder. At the turn end one `CronDelete` clears the refusal, where a token would let
  the incident itself through.
