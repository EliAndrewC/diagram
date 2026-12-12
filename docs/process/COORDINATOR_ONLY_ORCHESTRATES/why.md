The coordinating session's context is the one every dispatch, every review round and every exchange with the GM passes through.
Each spec it drafts, file it edits or carry it runs by hand spends that context on work an agent or a builder does as well in its
own, and fills the GM's view with diffs where he expects dispatches and answers. So the session hands the work off.

- **`main_session_alone`: a subagent is who the work goes to.** The hook tells the main session by the payload's missing
  `agent_id`, as the pool-idle and context-cap guards do. A session the lane's runner started is the lane's agent, not the GM's
  coordinator.
- **`pool_required`: a session with no builders has nobody to hand the work to.** The rule would only block it.
- **`spec_and_plan_writes`: a spec or plan is the `spec-cycle` agent's, from draft to FAITHFUL.** The loop of draft, review and
  apply spends the agent's context, and the session gets back one line.
- **`code_writes` and `other_writes` list what the session keeps, not what it may not write.** Its own files are few and stable;
  every other file goes to a builder, and the refusal names the task that automates each hand fix it used to make. The kept list
  is one shared list (`l7r_shared::coordinator`) that `make file-staged` reads too, so what the session may write and what it
  commits cannot drift apart.
- **`git_discards`: a discard brings no text the session wrote.** A git discard puts the committed text back and writes
  nothing new: `checkout [HEAD] -- <paths>`, a sole `checkout <path>`, or `restore` from no source or `HEAD`. A conflict's
  side (`--ours`, `--theirs`, `-m`), another revision's text (`restore --source=<rev>`, `checkout <rev> --`) or a patch brings
  text the session chose, so it is a write. Only `other_writes` lets a discard through; a discard of a spec or code file is a
  git write `spec_and_plan_writes` or `code_writes` still holds.
- **`carries` treats `git merge` and `git cherry-pick` as `make carry`.** Each is the same carry by another command, and the
  hook, which tells the main session apart (`main_session_alone`), judges it. Only one naming a revision carries: `--abort`,
  `--continue`, `--quit` and `--skip` name none and pass, since they end or finish a carry already begun.
- **`git_writes`: a git write of a held file is that file written.** It is judged as an Edit of the paths it names: a
  `checkout <rev> -- <paths>` or `restore` by its paths, a directory as held where a held file can lie under it, an `apply` by its patch's
  `---`/`+++` paths, and `stash pop` or `stash apply` as a write of the whole tree, which `code_writes` holds, since a stash
  names no path.
  - Its limit: a write a program makes inside itself, whose paths no word of the command names (`make` and its recipes, a script
    run by name, a patch on stdin, a formatter, a whole-tree sync), is not seen; seeing it means running the program's logic in
    the hook on every call.
- **`log_scripts` counts commands, not intent.** A one-line read of a log is the session's; a script over one (an interpreter, a
  loop, a third command) is a measurement and goes to an agent whose context it spends, the line drawn at `ONE_LINE_COMMANDS`.
  The count is of one pipeline: two pipelines reading the logs (`tail -n 50 <log>; wc -l <log>`) are refused however short,
  since each read adds a figure the session puts together; a width cut (`cut -c`, `head -c`) is not counted, and a log only
  named, not read by a path, is no read.
- **`unbriefed_edits` holds the coordinator's tree, not the subagent.** A builder dispatched through `make builder-brief` carries
  the `BUILDER-BRIEF` line and works in a pool tree; one briefed by hand edits the coordinator's tree. Judged at the edit, every
  such builder is seen, and a reader, making no edit, is never refused. A defined agent passes (`spec-amend` writes a spec in
  the tree by design), and so does a subagent whose dispatch cannot be read: a guard that cannot see the brief does not guess.
  - Its limit: a subagent's shell writes (a redirect, `sed -i`) are not seen; only its Edit, Write and `NotebookEdit` are
    judged, the calls the hand-briefed builders it was drawn from made.
- **`scratchpad_reads` refuses the Read tool, not the reading.** The harness re-attaches what the Read tool read, not what a
  `cat` printed, so the main session reads a scratchpad file through Bash. It covers any Claude scratchpad, not only the
  session's own: a handover the session reads is often an earlier session's. A subagent's Read passes: a builder reads its
  brief with the Read tool by design and ends at its report, never living through a compaction.
- **`small_doc_edits`: a few lines of a doc are the session's to fix.** Filed straight onto `staging`, the edit meets the checks
  a builder's would. A spec or plan, a `plan/` part with them, is never one: it is the feature's contract, judged by
  `spec-fidelity`, and stays `spec_and_plan_writes`'. Its size is counted on the old and new text an Edit states. Its quotations are compared across the whole
  file before and after, so a fragment of one or a span wrapped over lines is still seen; a quoted span pairs only within its
  paragraph, so a stray mark bars no edit pages away, and a quote in code is a command, not anyone's words: a code span's or fenced block's quotes and a
  straight-quoted value after `=` (`KEY="value"`, even in prose) are no quotation.
- **`edit_permit`: the Edit and Write tools carry no command to hold a token.** Their escape is stated in a Bash command, and so
  holds for a time, `PERMIT_SECONDS`, not for one call. The token must be used, not mentioned: one inside quotes, a heredoc or
  a search pattern opens nothing, so a commit message or `grep` naming it grants no permit.
- **`escapes_separate`: a carry's conflict repair states both.** The repairs after a carry are writes, a different act from the
  carry, so each escape counts its own.
