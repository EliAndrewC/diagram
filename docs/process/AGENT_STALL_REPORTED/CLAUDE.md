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
- `stalled_builder_named`: the idle check after a Stop names each builder the session dispatched that reads as running but has no
  live work - no run or sub-agent of its own, and not itself on the harness's list - and has written nothing for 600 s
  (`STALL_SECS`, a GUESS), while its task is in progress. A hold on the feature does not silence it. It is said once while its line
  is unchanged. Wake it with the `SendMessage` the line gives; past the context cap, dispatch a fresh builder from its handoff.
- `looks_outlast_a_watch`: that check looks again, each 60 s (`RECHECK_SECS`, a GUESS) while a builder's own work runs, for up to
  2,400 s (`WAIT_SECS`). Work still running then is handed on by one short wake: end the turn, and the next Stop starts a new check.
