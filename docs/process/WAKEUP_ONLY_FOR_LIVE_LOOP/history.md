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
- **Rejected**: the second entry: a process more on every real call, against the rule of one process for a tool call. The pattern: every
  guard would rest on a harness behavior no test covers.
- **Reopens**: a real `ScheduleWakeup` call whose input reaches the guard as no JSON.

## 2026-11-23: the turn-end refusal kept when the nudges went (451 T183)

- **Weighed**: every refusal of a turn end, each classed as something the session must do before it stops or a nudge to keep working.
- **Taken**: `stale_blocks_turn_end` unchanged: a wakeup that outlives its purpose is the first class.
- **Reopens**: a turn end held for a wakeup that the session rightly left pending.

## 2026-12-09: no cron pending, no transcript read (477 T288)

- **Weighed**: the whole transcript read at every turn end, against a read only where a cron is pending. The read took 0.66 to 2.8 s on
  the coordinator's 765 MB transcript (the commit 68f4257ba9).
- **Taken**: the first half of `turn_end_reads_gain`; which wakeups are refused did not change.
- **Rejected**: the read at every turn end: with no cron pending it can find nothing.
- **Reopens**: a stale wakeup that the turn end's input does not list as a pending cron.

## 2026-12-16: only what the transcript gained is read (477 T627)

- **Weighed**: with a cron pending the transcript was still read whole at each turn end: 3.60 s at the median and 33.9 s at most, over
  167 turn ends of the coordinator. Against it, a read from where the last one ended.
- **Taken**: the second half of `turn_end_reads_gain`. On the coordinator's 915 MB transcript one turn end went from 51.3 s to 19.7 s at the
  first read, then 0.083 and 0.040 s.
- **Rejected**: the whole read each time, for those figures.
- **Reopens**: a wakeup or a loop missed because a transcript changed in the part already read.

## 2026-12-24: the turn end takes a refused call's prompt for a wakeup, and the code is what is wrong (526 T56)

- **Weighed**: the decision, that a `CronCreate` reminder is never named, against the code, which matches a pending cron to the prompt of
  every `ScheduleWakeup` call, refused ones included.
- **Taken**: `reminder_never_named` as it was decided; the difference is a fault of the code, filed as 526 T77.
- **Rejected**: writing the match as the rule: no ruling weighed it.
- **Reopens**: 526 T77 finding that a refused call cannot be told from one that ran.
- **Measurements**:
  - `measurements/results/2026-12-24T20-55-00Z`: 304 refusals from 2026-11-24 to 2026-12-23, all `unreadable` and none naming a session,
    300 of them on 2026-12-07; no refusal of a call outside a loop and no turn end held.
