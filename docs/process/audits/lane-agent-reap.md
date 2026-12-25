---
kind: adopted
title: a runner-started headless agent ended fifteen minutes after its work is done, killed a minute after an ignored TERM
for: a tier review, fix-up check or fix-up builder the lane's runner started stops holding memory and a process once its work is recorded, where a user-level Stop hook's waiter would hold its `claude -p` open for hours (lane-224's review, 10 h 46 min, 2026-12-06)
measured: unmeasured
first-audit: the reaps - each `reap` move of the lane's log beside its agent's output file and, for a builder, its report file's write time - once 477 T05 has landed
measurement: none yet - no reap has run on a landed 477 T05
command: jq -c 'select(.event=="move" and .move=="reap")' "$(git rev-parse --git-common-dir)"/l7r-lane/lane.jsonl
falsifier: a reaped builder whose report file under l7r-reports was not yet written at its reap's time, or a reaped agent whose output file ends mid-message
threshold: 1 such reap (GUESS)
cost: none of a session's time; a lingering agent's memory for at most the grace past its work's end
last-audited: never
cadence-days: 30
covers: REAP_S
covers: KILL_S
covers: TERM_S
covers: FINAL_S
covers: CHECKING_S
---
<!-- PROCESS: LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it -->
<!-- PROCESS: LANE_AGENT_ENDED_BY_RUNNER.term_then_kill -->
`dispatch/reap.rs` (477 T05) ends each agent the runner started that still lives after its work is done - its reply recorded,
its fix-up commit at the batch's ref, or its batch ended - once its work and its output file have both stood still for
`REAP_S` = 900 s (`LANE_AGENT_REAP_S`), a GUESS: a builder writes its report and final message after its hand-in, and an agent
its final message after its reply, so a reap at once would cut them; fifteen minutes is short against lane-224's 10 h 46 min and
inside the runner's hour of idling (`LANE_IDLE_S`), so the runner that saw the work end is still there to end the agent.
`KILL_S` = 60 s, a GUESS: a `claude -p` ends at once on TERM, so the KILL is a bound on one that does not. Weighed: no grace (a
builder's report lost); the agent's own end only (lane-224's 10 h 46 min); a census of the processes under the agent (a hook's
waiter cannot be told from a builder's own `make` by its command line).

`TERM_S` = 10 s (`LANE_RUN_STOP_TERM_S`, 494 T49), a GUESS with no measurement of its own, is the same bound for a run-list builder
the session stops (`make run-stop`, `dispatch/run/stop.rs`): shorter than `KILL_S` because the session waits on the command, where
the reap's next sweep sends its KILL.

<!-- PROCESS: LANE_AGENT_ENDED_BY_RUNNER.final_message_is_its_end -->
`FINAL_S` = 30 s (`LANE_FINAL_REAP_S`, 494 T90), a GUESS, is the grace of a builder whose final message stands in its transcript
(`dispatch/finished.rs`): nothing of its work comes after it, so the 900 s, which wait for that message, do not apply. Of 555 builder
sessions from 2026-12-15 to 12-19 a Stop hook sent 15 back to work after a final message, the last 10.1 s on; of the 527 that ended
on one, 520 were gone within 6 s and the host's `memwatch` Stop hook held 7 for 783 to 1,128 s.

<!-- PROCESS: LANE_AGENT_ENDED_BY_RUNNER.own_make_holds_end -->
`CHECKING_S` = 5,400 s (497 T22), a GUESS, is how long a live `make` of a run-list builder's own holds its end
(`dispatch/run/report.rs`). Of the 1,638 `make builder-checks` runs read to their end in the builders' transcripts of 2026-12-12 to
12-19 (first call to last result, build-slot waits included), the median took 58 s, 99% at most 1,637 s, six over 3,600 s and one
over the bound (5,692 s). It stands beside a rule with no number: a report that is a draft ends nothing. Of the 22 reaps `its report
is written` to 2026-12-19, six ended a builder whose report was a draft (496 T28, 495 T22, 494 T83, 494 T63, 497 T07 twice).
