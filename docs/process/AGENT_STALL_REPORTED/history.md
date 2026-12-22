## 2026-08-28: a stalled agent is reported at the prompt (143 T21, 150 T33)

- **Weighed**: two sessions answered the GM's ask of that day (150 T33 records it; so does the header of the script in commit
  0eada3a01c). One wrote a report at the next prompt, with a watch for a `Monitor`; the other a Stop hook that refused the end of a
  turn once for each pending agent and handed over a watchdog to run.
- **Taken**: the report and the watch, as `stall_reported`, `watched_midturn` and `stall_shape`, at the merge of 2026-08-29. The
  dropped script's one extra answer was carried over as `pending_listed`, for the pairing guard (151 T031).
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
  `watched_midturn`).
- **Rejected**: removing the script with its shell code, which would break the command the report prints.
- **Reopens**: no message or session names the path any more.

## 2026-12-21: a prompt reads only what moved (477 T303, 501 T20)

- **Weighed**: the scan read a fixed 64 KiB from the end of each stale transcript, 30 MB a prompt over 470 of them. With that cut, it
  still read 263 stale transcripts again at every prompt.
- **Taken**: `moved_alone_read`. The read starts at 4 KiB and doubles up to 64 KiB (477 T303: a median of 0.134 s down to 0.061 s),
  and a type once read is kept until its file moves (501 T20).
- **Rejected**: the fixed step, since the last lines measured were 2.1 KB at the median and 26.6 KB at most.
- **Reopens**: the guard's own reading, not a stalled machine, taking a prompt past 1 s.

## 2026-12-22: the rules named, the label corrected (502 T59)

- **Weighed**: the old text was labeled a convention because no record of the GM's ask had been found in the requests or
  `docs/gm-rulings.md`. 150 T33's task line and commit 0eada3a01c hold it.
- **Taken**: the label `RULED` for the decision; its three limits stay GUESSes. The guard's blindness to a workflow's agents is a
  fault of the code, filed as 502 T62.
- **Rejected**: narrowing `stall_shape` to the agents the code sees, since no ruling narrowed it.
- **Reopens**: in the span of the last 50 landed tasks, more than 1 agent reported that then went on by itself, each
  taken as a task of its own: over 2% of tasks, a bound from above, since the guard log names no task (a GUESS).
- **Measurements**:
  - 2026-12-22T22-13-47Z: 13 reports of 13 agents since 2026-11-22; the 2 whose transcripts are kept wrote nothing more.
