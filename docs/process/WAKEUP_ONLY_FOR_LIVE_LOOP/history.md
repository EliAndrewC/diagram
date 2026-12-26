## 2026-09-26: a wakeup refused at the call and at the turn end (263 T03)

- **Weighed**: a saved note to cancel fallback wakeups, against a guard, on the GM's words in 263's `request.md`. Then, for the guard:
  whether an escape opens it, whether any `/loop` exempts a session or only a live one, and whether the turn end is held once for each
  wakeup or every time (263's spec, its review's first round). How a wakeup is told from a reminder (263 research R1, one of each
  created and read) and a live loop from a stopped one (263 research R3, one loop run). What an unreadable transcript does (263 D4).
- **Taken**: both layers: `outside_loop_refused`, `fallback_in_loop_refused`, `live_loop_read`, `ending_passes`,
  `stale_blocks_turn_end`, `reminder_never_named`, `unreadable_split` and `no_escape`; their reasons are in `why.md`.
- **Rejected**: the note: a rule that depends on being remembered is the one that gets broken. A `WAKEUP_OK` escape: no case outside a
  loop needs it. An exemption for every session that had run a loop: a stopped loop would cover a later fallback. A once-only valve at the
  turn end: the wakeup would stay pending past it. Failing open at the call: the incident would pass whole.
- **Reopens**: the harness stops waking a session when its background work finishes, or its turn-end input names the tool that made a cron.

## 2026-10-10: the exception goes to the round arbiter, not the GM (379 T11)

- **Weighed**: who answers a case that seems to need an escape: the GM, as the refusal said, or the round arbiter first (379 FR-009, any
  process stop).
- **Taken**: the arbiter first, in `no_escape`: how the process goes is its question, and the GM sees the ruling in the review after
  landing.
- **Rejected**: asking the GM: he is left the questions about what he wants built.
- **Reopens**: a ruling that gives this guard's exceptions back to the GM.

## 2026-11-08: an input that is not JSON passes (449 T038)

- **Weighed**: keeping the refusal of a hook input that is not JSON when the guard moved to Rust. The shell guard knew the tool from its
  settings entry alone; the one Rust process is not told it. The routes were a second settings entry, an entry whose pattern leaves
  `ScheduleWakeup` out of the others, or the suite case's verdict changed.
- **Taken**: `not_json_passes`, by the round arbiter's ruling `ask:449-T038-garbage`; `unreadable_split` stood as it was.
- **Rejected**: the second entry: a process more on every real call, against the rule of one process for a tool call. The pattern: the
  ruling rejects it and gives no reason of its own; the question put to the arbiter (`ask:449-T038-garbage`, its `asked` text) gave
  this one: every guard of every tool would rest on a harness behavior no test covers, and if the harness rejected the pattern, all
  the Rust guards would silently stop.
- **Reopens**: a real `ScheduleWakeup` call whose input reaches the guard as no JSON.

## 2026-11-23: the turn-end refusal kept when the nudges went (451 T183)

- **Weighed**: every refusal of a turn end, each classed as something the session must do before it stops or a nudge to keep working.
- **Taken**: `stale_blocks_turn_end` unchanged: a wakeup that outlives its purpose is the first class.
- **Reopens**: a turn end held for a wakeup that the session rightly left pending.

## 2026-12-09: no cron pending, no transcript read (477 T288)

- **Weighed**: the whole transcript read at every turn end, against a read only where a cron is pending. The read took 0.66 to 2.8 s on
  the coordinator's 765 MB transcript (the commit 68f4257ba9).
- **Taken**: the first half of `turn_end_reads_gain`; which wakeups are refused did not change.
- **Rejected**: the read at every turn end: it cost 0.66 to 2.8 s each time.
- **Reopens**: a stale wakeup that the turn end's input does not list as a pending cron.

## 2026-12-16: only what the transcript gained is read (477 T627)

- **Weighed**: with a cron pending the transcript was still read whole at each turn end: 3.60 s at the median and 33.9 s at most, over
  167 turn ends of the coordinator (477 T627's plan entry,
  `specs/477-lane-builder-followups/archive/plan-done/452-T627-T627.md`, from the guard log's `stop-timing.tsv`). Against it, a read
  from where the last one ended.
- **Taken**: the second half of `turn_end_reads_gain`. On the coordinator's 915 MB transcript one turn end went from 51.3 s to 19.7 s at the
  first read, then 0.083 and 0.040 s (the same plan entry, the guard run alone with a cron pending).
- **Rejected**: the whole read each time, for those figures.
- **Reopens**: a wakeup or a loop missed because a transcript changed in the part already read.

## 2026-12-24: the turn end takes a refused call's prompt for a wakeup, and the code is what is wrong (526 T56)

- **Weighed**: the decision, that a `CronCreate` reminder is never named, against the code, whose fault `reminder_never_named` in
  `why.md` states.
- **Taken**: `reminder_never_named` as it was decided; the difference is a fault of the code, filed as 526 T77.
- **Rejected**: writing the match as the rule: no ruling weighed it, and a reminder the GM asked for would hold every turn end, with
  the refusal telling the session to delete it.
- **Reopens**: 526 T77 finding that a refused call cannot be told from one that ran; or a session refused a `ScheduleWakeup` sets the
  same fallback through `CronCreate` in the same words, unasked by the GM, and it stays pending after its work landed.
- **Measurements**:
  - `measurements/results/2026-12-24T20-55-00Z`: 304 refusals from 2026-11-24 to 2026-12-23, all `unreadable` and none naming a session,
    300 of them on 2026-12-07; no refusal of a call outside a loop and no turn end held.

## 2026-12-26: a refused call's prompt is no wakeup (S1438)

- **Weighed**: the fault 526 T56 filed: the guard kept a `ScheduleWakeup` prompt when the call was made, before its result said whether
  it ran. The same was true of the two loop events, the `loop` skill and `stop: true`.
- **Taken**: `reminder_never_named` stands as decided, and the code now keeps it: a call counts once its result is no error. In
  `live_loop_read` a refused skill call starts no loop and a refused stop ends none. What an older guard kept of a transcript is not
  taken, since it holds refused prompts.
- **Rejected**: dropping the prompt when a refusal follows: an earlier call that ran in the same words would be forgotten with it.
- **Reopens**: a session refused a `ScheduleWakeup` sets the same fallback through `CronCreate`, unasked by the GM, and it stays
  pending after its work landed.
