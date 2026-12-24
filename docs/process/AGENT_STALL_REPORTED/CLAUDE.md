A background agent that stalls is reported to its session, never assumed to be running

- `stall_shape`: an agent has stalled when its transcript's last record waits for the model's reply (a `user` record, such as a tool
  result, or an `api-request`) and the file has not moved for 300 s (`AGENT_STALE_S`, a GUESS). One ending on an `assistant`
  record, on a workflow agent's structured answer (`toolEndsTurn`) or on `[Request interrupted by user` is not stalled; one unmoved
  for more than 2 days (`AGENT_RECENT_S`, a GUESS) is ignored.
- `stall_reported`: at the session's next prompt each of its stalled agents is listed, one a workflow launched among them. Stop it
  (`TaskStop`), then relaunch its batch or read the rest in a new background agent, never in a foreground `WebFetch` batch. For a
  workflow's agent, stop the workflow and resume its run (`resumeFromRunId`). It refuses nothing, so has no escape.
- `watched_midturn`: `scripts/hooks/agent-stall-hooks.sh watch <subagents dir>` under a `Monitor` reports a stall within the turn,
  looking every 30 s (`AGENT_TICK_S`, a GUESS), each stall once until its transcript moves.
- `ack_ends_it`: a stall is reported at every prompt until acknowledged. Once it is handled, run the `ack` command its report
  prints, exactly; that agent is never reported again.
- `pending_listed`: `scripts/hooks/agent-stall-hooks.sh pending <subagents dir>` lists each agent whose transcript ends on a
  record that waits for a reply, whatever its age.
- `moved_alone_read`: a prompt reads the last record alone, and only of a stale transcript that moved since it was last read.
