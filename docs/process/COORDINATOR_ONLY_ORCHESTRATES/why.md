The coordinating session's context is the one every dispatch, every review round and every exchange with the GM passes through.
Each spec it drafts, file it edits or carry it runs by hand spends that context on work an agent or a builder does as well in its
own, and fills the GM's view with diffs where he expects dispatches and answers. So the session hands the work off. The rule is a
guard and not a note because the note failed: on 2026-11-28 the session wrote two spec amendments through ten review rounds and
hand-landed five changes, then said it would stop, and nothing in the next session's context held it to that.

Why each part is built as it is:

- **The main session alone, and only in a clone with a builder pool.** A subagent is who the work goes to, and a session with no
  builders has nobody to hand it to. The hook tells the main session by the payload's missing `agent_id`, as the pool-idle and
  context-cap guards do; the gate's carry cannot, which is why (c) is the hook's and not the carry's.
- **(a) names one dispatch.** An amendment's draft, review and apply loop took six of the session's turns a review; the
  `spec-cycle` agent runs it to FAITHFUL and returns one line (464 T84). A new feature's first spec and each Review history line are
  the agent's too.
- **(b) and (d) list what the session keeps, not what it may not write.** Its own files are few and stable (`tasks.md`,
  `request.md`, the reviewer notes and their ledgers, the review ledger, its git directory, where its make targets write); every
  other file goes to a builder, and the refusal names the task that automates each hand fix it used to make (464 T118/T133, T130,
  461 T254). The shell's writes take the same list (461 T260), since a heredoc into `docs/process/audits/` had passed where the
  Edit tool was refused. A git discard, which puts the committed text back, writes nothing new and is left free.
- **(c) treats `git merge` and `git cherry-pick` as `make carry`.** Each is the same carry by another command.
- **A git write's files are judged as an Edit's, all git forms or none** (461 T148). A guard that sees some git writes and not
  others reads as one that sees them all. What it still cannot see is a write a program makes inside itself, whose paths no word
  of the command names (`make` and its recipes, a script run by name, a patch on stdin, a formatter, a whole-tree sync): seeing
  them means running the program's logic in the hook on every call.
- **(e) counts commands, not intent.** A one-line read of a log is the session's; a script over one (an interpreter, a loop, a
  third command) is a measurement and goes to an agent whose context it spends. The line, `ONE_LINE_COMMANDS` (2), is a GUESS.
- **(f) holds the coordinator's tree, not the subagent.** A builder dispatched through `make builder-brief` carries the
  `BUILDER-BRIEF` line and works in a pool tree; one briefed by hand edits the coordinator's tree, which the earlier STOP POINT
  rule mostly missed (470 T13).
- **(g) refuses the Read tool, not the reading.** A file the Read tool read is re-attached whole after every compaction; a `cat`
  through Bash is not (470 T102). A subagent's Read passes: it ends at its report.
- **(h) lets a small doc edit through, filed straight onto `staging`.** A doc tweak sent as a builder task costs a brief, a
  builder, its checks and a hand-in, and the escape counts against the guard's falsifier (477 T273). Only the Edit tool states its
  old and new text, so only an Edit can be judged small. A quotation, a generated file, a pool map's notes (the engine reads them)
  and a test fixture are never a small tweak; a file refused for what it is names its own route, not the small edit.
- **The escapes are a stated reason, recorded,** so `make guard-log` counts each use against the falsifier. The Edit and Write
  tools carry no command, so a reason stated in any Bash command opens a ten-minute permit (`PERMIT_SECONDS`, a GUESS) rather than
  a token in the edited text, which would stand in the file. `CARRY_HERE_OK` and `COORDINATOR_EDIT_OK` do not cover each other, so
  a carry's conflict repair states both; a mention of either token opens nothing.

Origin: 461 T129, widened by 461 T148, T255 and T260, 464 T84, 470 T13 and T102, and 477 T273. The guard's tests:
`tests/hooks/test-coordinator-hooks.sh`.
