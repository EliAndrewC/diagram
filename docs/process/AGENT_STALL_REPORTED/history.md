## 2026-08-28: a stalled agent is reported at the prompt (143 T21, 150 T33)

- **Weighed**: two sessions answered the GM's ask of that day (150 T33 records it; so does the header of the script in commit
  0eada3a01c). One wrote a report at the next prompt, with a watch for a `Monitor`; the other a Stop hook that refused the end of a
  turn once for each pending agent and handed over a watchdog to run.
- **Taken**: the report and the watch, as `stall_reported`, `watched_midturn` and `stall_shape`, at the merge of 2026-08-29. The
  dropped script's one extra answer was carried over as `pending_listed`, for the pairing guard (151 T031).
- **Taken**: the limit of 2 days, there since the script's first form (commit 0eada3a01c, `AGENT_RECENT_S`). The decision's text did not
  name it until 2026-12-22. No ruling and no reason for it is recorded.
- **Rejected**: the Stop hook. It would have held a turn for an agent, which the doctrine the GM had ruled on declines
  (`docs/process/iteration-loop/part-2.md` records the choice).
- **Reopens**: a stall found by hand that neither the prompt nor the watch reported.

## 2026-08-30: the report prints the whole ack command (commit a9faf794ee)

- **Weighed**: a stall handled 20 minutes earlier was reported four more times. Its session had acknowledged it with the tasks
  directory its notification named, where no mark is read. No task records the change.
- **Taken**: the report prints the command with the scanned directory filled in (`ack_ends_it`).
- **Rejected**: leaving sessions to work around it, since a guard that fires on finished work teaches them to ignore guards.
- **Reopens**: an acknowledged stall reported again.

## 2026-10-03: one process reads every transcript (commit 07418d3682)

- **Weighed**: a process for each transcript took 24 s in a session of 567 agents, and the prompt hook, then limited to 15 s, was
  dropped with its report. No task records the change.
- **Taken**: one process for the scan, 0.15 s on the same session.
- **Rejected**: a process for each transcript, for that cost.
- **Reopens**: the scan dropped at the prompt hook's time limit.

## 2026-11-08: the script's path outlives its port (449 T015)

- **Weighed**: the guard moved to Rust, while sessions still ran `watch` and the printed `ack` command by the script's path.
- **Taken**: every mode ported, and `scripts/hooks/agent-stall-hooks.sh` kept to pass its arguments on (`ack_ends_it`,
  `watched_midturn`). 449 T015's task line called for removing the script; its plan's decision (b) kept it instead, until 449 T051
  (`specs/449-rust-codebase/archive/plan-done/001-T001-T033.md`), and it still stands.
- **Rejected**: removing the script with its shell code, as the task line had it. The plan's reason: the guard's own report and
  `engine-freeze-hooks`'s refusal both print the exact `ack` command by that path, and a session runs `watch` under a `Monitor`.
- **Reopens**: no message or session names the path any more.

## 2026-12-21: a prompt reads only what moved (477 T303, 501 T20)

- **Weighed**: the guard took 0.08-0.54 s a prompt, over the GM's bar of a fraction of a second (477 T303). It read a fixed 64 KiB
  from the end of each stale transcript, 30 MB a prompt over 470 of them on 2026-12-09 (the comment on `last_line` in
  `rust/guard/run_state/src/guards/agent_stall_hooks.rs`). With that cut, 17 prompts still took 1.0 s or more from 2026-12-20 to
  2026-12-21 (501 T20), and 263 stale transcripts were read again at every prompt
  (`specs/501-lane-builder-followups-8/archive/plan-done/013-T20-T20.md`).
- **Taken**: `moved_alone_read`, its growing read (477 T303) and its kept types (501 T20), as `why.md` gives them. The growing read
  took the median from 0.134 s to 0.061 s (`specs/477-lane-builder-followups/archive/plan-done/069-T303-T303.md`).
- **Rejected**: the fixed step, since the last lines measured on 2026-12-09 were 2.1 KB at the median and 26.6 KB at most (the same
  plan of 477 T303).
- **Reopens**: the guard's own reading, not a stalled machine, taking a prompt past 1 s.

## 2026-12-22: the rules named, the label corrected (502 T59)

- **Weighed**: the old text was labeled a convention because no record of the GM's ask had been found in the requests or
  the dated rulings files. 150 T33's task line and commit 0eada3a01c hold it.
- **Taken**: the label `RULED` for the decision; its three limits stay GUESSes.
- **Rejected**: keeping the label as a convention, since 150 T33's task line and commit 0eada3a01c hold the GM's ask.
- **Reopens**: in the span of the last 50 landed tasks, more than 1 agent reported that then went on by itself, each
  taken as a task of its own: over 2% of tasks, a bound from above, since the guard log names no task (a GUESS).
- **Measurements**:
  - 2026-12-22T22-13-47Z: 13 reports of 13 agents since 2026-11-22; the 2 whose transcripts are kept wrote nothing more.

## Where the code and the text disagreed at the close-out (502 T59, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `scan` in `agent_stall_hooks.rs` (502 T62): `std::fs::read_dir(dir)` lists the `subagents` directory alone and never the directories below it.
- **Taken**: the text stands, as decided before the conversion (`stall_shape`, `stall_reported`), and the code is to follow, filed as 502 T62.
- **Rejected**: the text brought to the code: it would accept what the faults do: a stalled agent launched by a workflow is reported neither at a prompt nor by the watch, so the session goes on waiting for it. No ruling narrowed `stall_shape`.
- **Reopens**: a workflow is found to tell the session itself of each of its agents that hangs, so a report at the prompt only repeats a stall already announced (502 T62).

## 2026-12-23: a workflow's agents are read too (502 T62)

- **Weighed**: `scan` read the `subagents` directory alone. Of the transcripts kept on 2026-12-23, 5,357 are workflow agents', in
  `subagents/workflows/<run>/`, and 5,287 of those end on a `user` record though they finished: their structured answer's tool
  result, marked `toolEndsTurn`. Two workflow agents had hung, 20 and 29 hours before, each on an `api-request`, a record the harness
  writes after the `user` record as it asks the model; neither was reported. The figures are from 502 T62's plan section, a script's
  reading of the last record of every transcript kept. The task line's 1,008, counted the day before, has no method recorded, so why it is
  smaller is not known.
- **Taken**: `stall_reported` reads the workflow directories and names the run to resume. `stall_shape` counts an `api-request` as
  waiting, and a `toolEndsTurn` result or an interruption as ended. No ruling of the GM's changed that condition: the task's plan section
  did, to report the agents that hang and none that finished.
- **Rejected**: reading the directories with the old shape, which would have reported every finished workflow agent at every prompt.
- **Reopens**: the harness stops writing `toolEndsTurn`, or a workflow is found to tell the session of each of its agents that hangs.

## 2026-11-23: a builder waiting on a dead watch is named (451 T193)

- **Weighed**: which agents to name. A builder waited about an hour on a watch that had ended, while the idle check stayed silent
  because a tracked agent counted as running. Replayed over that day's Stops, every agent with no live work would have been 21 named
  (the replay is in 451 T193's plan section, as is every figure here).
- **Taken**: `stalled_builder_named`, for builders of an open task: 5 named in the same replay, none of them at work.
- **Rejected**: every agent that reads as running, since the oldest of the 21 had been silent 6.7 days.
- **Reopens**: a builder named while it was at work, or one found stuck by hand that the check did not name.

## 2026-11-23: the check outlasts a watch, and names only work in progress (451 T201)

- **Weighed**: a wait of 600 s, against one that covers a `Monitor`'s cap; an open box, against a task in progress; and
  every hold read, against only one that names the task. A builder whose
  watch ended after the wait was named only at a later Stop, and two builders of tasks that were waiting or set down were named.
- **Taken**: `looks_outlast_a_watch`, and `stalled_builder_named` held to a task in progress, a hold that names the task alone read
  (451 T201's plan section; `why.md` has the reason).
- **Rejected**: a detached process that goes on looking: only the hook's own exit wakes the session.
- **Reopens**: the harness changes a `Monitor`'s cap, or stops honoring a hook `timeout` of 2,760 s.

## 2026-12-25: where the idle check's naming belongs (528 T67)

- **Weighed**: this decision, `SESSION_SET_DOWN_CHECKED`, `LIVE_RUN_NOT_ABANDONED`, `WAIT_BOUNDED_BY_PRODUCER` and `BUILDER_CONTEXT_CAP`.
- **Taken**: this one, as the same rule: a background agent that stalls is reported and not assumed to be running.
- **Rejected**: `SESSION_SET_DOWN_CHECKED`: it tells a session with nothing running to go on or set down, and its holds silence it.
- **Rejected**: `LIVE_RUN_NOT_ABANDONED`: it keeps an agent from ending while its run lives; here the run is over.
- **Rejected**: `WAIT_BOUNDED_BY_PRODUCER`: it is about a wait whose producer died; here the watch itself ended.
- **Rejected**: `BUILDER_CONTEXT_CAP`: it only chooses how a named builder is resumed.
- **Reopens**: the idle check goes away, or the naming changes for a reason that leaves the prompt's report as it was.

## 2026-12-25: where `make builder-status` belongs (S1410)

- **Weighed**: this decision, `SESSION_SET_DOWN_CHECKED`, `BUILDER_BRIEF_FROM_TOOLING` and `WAIT_BOUNDED_BY_PRODUCER`.
- **Taken**: this one, as `status_on_ask`. It is the same rule, an agent's state read and never assumed, asked by hand; and a change to
  what counts as stalled changes both.
- **Rejected**: `SESSION_SET_DOWN_CHECKED`: it tells an idle session to go on or set down, and the probe tells it neither.
- **Rejected**: `BUILDER_BRIEF_FROM_TOOLING`: it refuses a second builder a tree, for which a live one is only a fact it reads.
- **Rejected**: `WAIT_BOUNDED_BY_PRODUCER`: it says when a waiter's producer is dead, and the probe only prints that.
- **Reopens**: the probe reads a builder's state otherwise than the idle check does.

## 2026-12-25: a prompt looks at a settled transcript in its turn (S1560)

- **Weighed**: over 27 hours 24 prompts waited a second or more for this guard and 6 waited over 3, the longest 11.8 s (the rows of
  `stop-timing.tsv`). The coordinating session had 1,397 transcripts, 1,006 of them past the 2 days. The guard run alone read
  360 KB from the disk the first time (0.03 s) and nothing the second: it waits for the disk, for file times it mostly has no use for.
- **Taken**: `settled_in_turn`. Given up: an agent woken after it ended, that then stalls, is named up to 8 prompts later.
- **Rejected**: leaving out every transcript past the 2 days for good, since one can be woken.
- **Rejected**: asking the times from many threads at once: the same reads, in a shorter wait, on a disk that is already behind.
- **Reopens**: a stall found by hand that a prompt had passed over, or this guard at a prompt past 3 s again.

## 2026-12-25: one check goes on looking, and wakes nobody over work that goes on (S1794)

- **Weighed**: 451 T201's check gave up 2,400 s in and woke the session only so that the turn's end started another. That wake asked
  nothing of the session. It also passed over a builder with no run of its own that was still writing then, which was named by no
  check if it stalled later.
- **Taken**: `looks_outlast_a_watch` with a wait of a day, under a hook `timeout` of 86,400 s, and no wake for work that goes on. That
  the harness lets such a hook run long and still wake the session: 29 runs of the watchdog's entry past 2,900 s since 2026-12-13,
  each followed by the next turn end's start 9 to 436 s after its wake, the longest 20,818 s, and one entry standing at 30,632 s
  (`watchdog.jsonl` and `ps`, 2026-12-25). None has run the full day; one cut short ends as silently as the day does.
- **Rejected**: the wake kept and made rarer: it would still ask for nothing.
- **Rejected**: the wake dropped and the wait left at 2,400 s: a builder that stalled later would be named by no check.
- **Reopens**: a stalled builder found by hand that no check named, or a harness that stops honoring a long `timeout`.
