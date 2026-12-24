The harness tells a session when a background agent completes and says nothing when one hangs. A `source-reader` that hit a bad
certificate wrote no further record, and its session took it to be running for ten hours, until the GM asked.

- `stall_shape`: the transcript is the only sign of life there is. An agent waiting for its next turn leaves a tool result last, or
  the `api-request` the harness writes as it asks the model; a finished one leaves its own reply.
  - A workflow's agent asked for a structured answer finishes on that answer's tool result, which the harness marks `toolEndsTurn`:
    5,287 of the 5,357 workflow agents' transcripts kept on 2026-12-23. Without the mark each would be reported as stalled.
  - An agent that was stopped ends on `[Request interrupted by user`. Nothing is owed to it, so it is not reported.
  - An agent hung inside a tool call ends on the `assistant` record that made the call, so it is not reported. A long call at work
    looks the same.
  - No source gives a reason for the 300 s or the 2 days; both are GUESSes. Past the 2 days a stall goes unreported even if it was
    never acknowledged.
- `stall_reported`: a prompt is the first moment a hook can speak to a session that has ended its turn. Between prompts nothing is
  said unless a `Monitor` runs the watch. The report warns against foreground fetching because the session that found the first
  stall tried it: one hung fetch blocked the whole turn, and the GM's message waited an hour behind it. A workflow's agents write in
  `subagents/workflows/<run>/`, and that directory is read too. The report names the run, because the session cannot relaunch one of
  its agents alone.
- `watched_midturn`: a long turn has no prompt in it, so the watch covers that time. Nothing starts it; the session chooses to. It
  says a stall once because each line it prints interrupts the session. No source gives a reason for the 30 s.
- `ack_ends_it`: a handled stall's transcript can still end on a tool result, so the guard cannot always tell it from a new one.
  The report prints the whole command because the mark counts only beside the directory the guard scans; made anywhere else, it
  fails silently and the report comes back. An acknowledged agent that is resumed and stalls again is not reported:
  the mark is kept by the agent's id alone and does not lapse when its transcript moves. No source gives a reason for this.
- `pending_listed`: it answers a narrower question, whether an agent launched has yet to finish. It applies neither age limit, so
  an agent at work is listed too. No guard calls it now; it is run by hand.
- `moved_alone_read`: every prompt waits for the scan, and a hook past its time limit is dropped with its report (60 s for all the
  prompt's guards together, set in `.claude/settings.json`). A stale transcript does not move, so its last record's type is kept in
  the session's `stall-types.json` by the file's time and size. If that file cannot be read, every stale transcript is read again.
  The last record is read whole, whatever its size, so a stalled agent whose last record is long is still reported. The read goes
  back from the file's end, 4 KiB first and each further step twice the last, up to 64 KiB a step, until the line is whole. Both
  step sizes are GUESSes: 4 KiB is about two of the median last line (2.1 KB, measured 2026-12-09), and 64 KiB is the fixed step
  used before (`history.md`, 2026-12-21).
