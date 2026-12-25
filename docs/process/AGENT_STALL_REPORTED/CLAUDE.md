A background agent that stalls is reported to its session, never assumed to be running

- `stall_shape`: an agent has stalled when its transcript's last record waits for the model's reply (a `user` record, such as a tool
  result, or an `api-request`) and the file has not moved for 300 s (`AGENT_STALE_S`, a GUESS). One ending on an `assistant`
  record, on a workflow agent's structured answer (`toolEndsTurn`) or on `[Request interrupted by user` is not stalled; one unmoved
  for more than 2 days (`AGENT_RECENT_S`, a GUESS) is ignored.
- `stall_reported`: at the session's next prompt each of its stalled agents is listed, one a workflow launched among them. Stop it
  (`TaskStop`), then relaunch its batch or read the rest in a new background agent, never in a foreground `WebFetch` batch. For a
  workflow's agent, stop the workflow and resume its run (`resumeFromRunId`). It refuses nothing, so has no escape.
- `watched_midturn`: `scripts/hooks/agent-stall-hooks.sh watch <subagents dir>` under a `Monitor` reports a stall within the turn,
  a workflow's agents below that directory among them, looking every 30 s (`AGENT_TICK_S`, a GUESS), each stall once until its transcript moves.
- `ack_ends_it`: a stall is reported at every prompt until acknowledged. Once it is handled, run the `ack` command its report
  prints, exactly; that agent is never reported again.
- `pending_listed`: `scripts/hooks/agent-stall-hooks.sh pending <subagents dir>` lists each agent, a workflow's among them, whose
  transcript ends on a record that waits for a reply, whatever its age.
- `moved_alone_read`: a prompt reads the last record alone, and only of a stale transcript that moved since it was last read.
- `settled_in_turn`: a prompt looks once in 8 prompts (`SHARES`, a GUESS) at a settled transcript: one past the 2 days, or one that
  waits for nothing and has not moved for 2 hours (`SETTLED_SECS`, a GUESS). An agent woken from it that stalls is named within
  those 8. The watch and the scans run by hand look at every one.
- `stalled_builder_named`: the idle check after a Stop names each builder the session dispatched that reads as running but has no
  live work - no run or sub-agent of its own, and not itself on the harness's list - and has written nothing for 600 s
  (`STALL_SECS`, a GUESS), while its task is in progress. It is said once while its line is unchanged. Wake it with the
  `SendMessage` the line gives; past the context cap, dispatch a fresh builder from its handoff. It refuses nothing, so has no escape, and
  `ack` does not reach it. For a builder that is to stay stopped, set its feature down: that silences it, as a hold naming the task
  does; a hold on the feature's new work does not.
- `looks_outlast_a_watch`: that check looks again, each 60 s (`RECHECK_SECS`, a GUESS) while a builder's own work runs, for up to
  2,400 s (`WAIT_SECS`). Work still running then is handed on by one short wake: end the turn, and the next Stop starts a new check.
- `status_on_ask`: `make builder-status` gives the idle check's reading when asked: each builder of a task in progress, working or
  stalled; any other builder whose transcript moved within the 600 s, with its tree; each waiter on a dead producer. Read a builder's
  state there, never from its last message.
