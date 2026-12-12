The coordinating session's context is the one every dispatch, every review round and every exchange with the GM passes through.
Each spec it drafts, file it edits or carry it runs by hand spends that context on work an agent or a builder does as well in its
own, and fills the GM's view with diffs where he expects dispatches and answers. So the session hands the work off.

Why each part is built as it is:

- **`main_session_alone`: a subagent is who the work goes to.** The hook tells the main session by the payload's missing
  `agent_id`, as the pool-idle and context-cap guards do; the gate's carry cannot, which is why `carries` is the hook's and not
  the carry's. A session the lane's runner started is the lane's agent, not the GM's coordinator.
- **`pool_required`: a session with no builders has nobody to hand the work to.** The rule would only block it.
- **`spec_and_plan_writes` names one dispatch.** An amendment's draft, review and apply loop spent the session's turns round by
  round; the `spec-cycle` agent runs it to FAITHFUL and returns one line. A new feature's first spec and each Review history line
  are the agent's too.
- **`code_writes` and `other_writes` list what the session keeps, not what it may not write.** Its own files are few and stable;
  every other file goes to a builder, and the refusal names the task that automates each hand fix it used to make. The
  shell's writes take the same list, since a heredoc into `docs/process/audits/` had passed where the Edit tool was refused.
- **`git_discards`: a discard brings no text the session wrote.** A git discard puts the committed text back and writes
  nothing new: the session's discards were housekeeping after a make target's stray rewrite of a file it does not keep. Only
  `other_writes` lets it through; a discard of a spec or code file is a git write `spec_and_plan_writes` or `code_writes` still
  holds.
- **`carries` treats `git merge` and `git cherry-pick` as `make carry`.** Each is the same carry by another command.
- **`git_writes`: all git forms or none.** A guard that sees some git writes and not others reads as one that sees them all.
  - Its limit: a write a program makes inside itself, whose paths no word of the command names (`make` and its recipes, a script
    run by name, a patch on stdin, a formatter, a whole-tree sync), is not seen; seeing it means running the program's logic in
    the hook on every call.
- **`log_scripts` counts commands, not intent.** A one-line read of a log is the session's; a script over one (an interpreter, a
  loop, a third command) is a measurement and goes to an agent whose context it spends, the line drawn at `ONE_LINE_COMMANDS`.
- **`unbriefed_edits` holds the coordinator's tree, not the subagent.** A builder dispatched through `make builder-brief` carries
  the `BUILDER-BRIEF` line and works in a pool tree; one briefed by hand edits the coordinator's tree, which the earlier STOP POINT
  rule mostly missed.
- **`scratchpad_reads` refuses the Read tool, not the reading.** A file the Read tool read is re-attached whole after every
  compaction; a `cat` through Bash is not. A subagent's Read passes: it ends at its report.
- **`small_doc_edits` lets a small doc edit through, filed straight onto `staging`.** A doc tweak sent as a builder task costs a
  brief, a builder, its checks and a hand-in, and the escape counts against the guard's falsifier. Only the Edit tool states its
  old and new text, so only an Edit can be judged small. A quotation, a generated file, a pool map's notes (the engine reads them)
  and a test fixture are never a small tweak; a file refused for what it is names its own route, not the small edit.
- **`edit_permit`: an Edit's escape is a permit, not a token.** The Edit and Write tools carry no command, so a reason stated in
  any Bash command opens a permit for `PERMIT_SECONDS` rather than a token in the edited text, which would
  stand in the file.
- **`escapes_separate`: a carry's conflict repair states both.** The repairs after a carry are writes, a different act from the
  carry, so each escape counts its own; a token with no reason is refused, never read as the other's.
