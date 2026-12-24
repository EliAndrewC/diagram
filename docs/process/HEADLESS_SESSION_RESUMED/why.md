Nothing wakes a `claude -p` session: not a backgrounded command, a detached make or a background agent. One that ends its turn to wait
for its own check agents sits there though all of them have returned. Its process stays alive while it sits, so only its silence
shows the stall, and the runner watches for that.

- `stall_resumed`: the longest silence a working session shows is one foreground tool call, and the Bash tool's own ceiling is 10
  minutes. `STALL_AFTER`, 15 minutes, is past that. It rests on the tool's stated ceiling, not on a timing of sessions. `STALL_CHECK`,
  60 s, a GUESS, is how often the runner looks, so a stall costs at most a minute more.
  - The quiet is counted from the last write or from the start of this watch, whichever is later: a resumed session's transcript is as
    old as the wait before it, and would otherwise be ended as it started.
  - No usage-limit wait is owed, since a stall is not the limit. A session that failed is another matter: the runner waits and
    retries it, and no decision holds that yet.
  - With no process found there is nothing to end, and the runner looks again at the next check.
  - It covers the runner's own sessions alone: the stall was seen in one, and the watch stands beside the process the runner
    starts. Every other session is `STALLED_SESSION_MARKED`'s.
  - A fault of the code: a transcript whose last assistant entry is of no form the runner knows ends the watch at the first check
    past 5 quiet minutes, so that session is never ended at 15.
- `returned_resumed_early`: agents' writes count as activity, so 5 quiet minutes after a turn's end mean every agent has finished or
  is stuck, and the longer wait buys nothing. `RETURNED_AFTER`, 5 minutes, is a GUESS. A session in a tool call is excluded because its
  silence may be that call's. Why a session whose turn has ended with nothing waiting keeps the 15 minutes is unexplained: the
  sources state it and give no reason.
- `resumes_capped`: a session that stalls each time it is resumed would hold the queue for good. `STALL_RESUMES`, 8, is a GUESS: at 15
  minutes each it is about two hours of quiet. Early resumes count toward it too. The count is one run's, so a session taken up again
  by hand starts at none.
- `reports_handed`: the reports reach a headless session's transcript only as queued notices its process never reads, and Claude Code
  tells a resumed session that its agents did not finish, so without the file it would dispatch finished checks
  again. Only what came after the last notice taken up is handed over, since the session has read the rest. It holds for a resume after
  a failure and one asked for by hand as well, because the reports are lost the same way.
