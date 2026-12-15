The coordinating session's context is the one every dispatch, every review round and every exchange with the GM passes through.
Each spec it drafts, file it edits or carry it runs by hand spends that context on work an agent or a builder does as well in its
own, and fills the GM's view with diffs where he expects dispatches and answers. So the session hands the work off.

- **`main_session_alone`: a subagent is who the work goes to.** The hook tells the main session by the payload's missing
  `agent_id`, as the pool-idle and context-cap guards do. A session the lane's runner started is the lane's agent, not the GM's
  coordinator: it talks to no GM and works headless, so the rules kept for the GM's coordinator pass it.
- **`pool_required`: a session with no builders has nobody to hand the work to.** The rule would only block it.
- **`spec_and_plan_writes`: a spec or plan is the `spec-cycle` agent's, from draft to FAITHFUL.** The loop of draft, review and
  apply spends the agent's context, and the session gets back one line. The rule names `spec.md`, `plan.md` and the
  `plan/` parts alone: a dated `spec-<date>.md` beside the spec is `other_writes`', open to a small doc edit; why the line
  stops at those names no source says.
- **`code_writes` and `other_writes` list what the session keeps, not what it may not write.** Its own files are few and stable;
  every other file goes to a builder (`make builder-brief`), and the refusal names the task that automates each hand fix it used
  to make. Each kept file is a record the session writes as the GM's coordinator: a task filed in `tasks.md`, the GM's words
  appended to `request.md`, a process reviewer's note in the reviewer notes, the coverage ledger and the rulings `make
  coverage-checked` writes on them in its tree, and a ledger row in the review ledger's month files. A part a split file is
  cut into is kept as the whole file is. The list stops there because it grows only when a file the session's own make targets
  write in its tree is found refused; any other file is a builder's. The write rules hold the tree's working files alone: the
  git directory (the records and reports its make targets write, a builder's report), a scratchpad, a pool tree's files and
  the main checkout are no file of the tree.
- **`filings_own_files`: what the session may write and what it commits are one list.** The kept list is one shared list
  (`l7r_shared::coordinator`) that the guard and `make file-staged` both read, so a filing commits only the session's own files
  and the paths `FILES` names, and an agent's half-written draft standing in the tree is left there, named, not swept into it.
- **`git_discards`: a discard brings no text the session wrote.** A git discard puts the committed text back and writes
  nothing new: `checkout [HEAD] -- <paths>`, a sole `checkout <path>`, or `restore` from no source or `HEAD`. A conflict's
  side (`--ours`, `--theirs`, `-m`), another revision's text (`restore --source=<rev>`, `checkout <rev> --`) or a patch brings
  text the session chose, so it is a write. Only `other_writes` lets a discard through; a discard of a spec or code file is a
  git write `spec_and_plan_writes` or `code_writes` still holds. The line is drawn there because the discards the session was
  found making were all of files `other_writes` holds; a spec's or code file's discard stays refused as the rule first built it.
- **`carries` treats `git merge` and `git cherry-pick` as `make carry`.** Each is the same carry by another command, and the
  hook, which tells the main session apart (`main_session_alone`), judges it. Only one naming a revision carries; the flags
  that pass end or finish a carry already begun. A carry is a builder's hand-in (`make builder-done`) or the landing lane's; a
  sync with main is `scripts/sync-with-main.sh sync-in`. `CARRY_HERE_OK` is for a carry neither can make.
- **`git_writes`: a git write of a held file is that file written.** It is judged as an Edit of the paths it names, and goes the
  route that file's Edit would (`spec-cycle` for a spec or plan, `make builder-brief` for the rest): a
  `checkout <rev> -- <paths>` or `restore` by its paths, a directory as held where a held file can lie under it, an `apply` by
  its patch's `---`/`+++` paths, and `stash pop` or `stash apply` as a write of the whole tree, which `code_writes` holds, since
  a stash names no path. A patch the hook cannot read (a variable, a missing file) is a write of the whole tree, held by
  `code_writes`. Not read: `pull`, `reset`, `revert`, `clean`, `switch` and a whole-tree `checkout`. A patch the same
  command writes (`git diff -- <files> > p; git apply p`) does not exist when the hook runs, so it is read by the diff's files:
  a free file's diff and apply passes, a held file's is refused; one whose paths it cannot vouch for (an appended `>>`,
  another `-p` strip, `--directory`, a glob or braces) is a write of the whole tree. A patch on stdin is not seen, as below.
  - Its limit: a write a program makes inside itself, whose paths no word of the command names (`make` and its recipes, a script
    run by name, a patch on stdin, a formatter, a whole-tree sync), is not seen; seeing it means running the program's logic in
    the hook on every call.
- **`log_scripts` counts commands, not intent.** A one-line read of a log is the session's; a script over one (an interpreter, a
  loop, a third command) is a measurement and goes to a measurement builder or a read agent whose context it spends, the line
  drawn at `ONE_LINE_COMMANDS` (2, a GUESS). The count is of one pipeline: two pipelines reading the logs
  (`tail -n 50 <log>; wc -l <log>`) are refused however short, since each read adds a figure the session puts together; a
  width cut (`cut -c`, `head -c`) is not counted, since it shows the same read, and a log only named, not read by a path, is
  no read. No case is named for `COORDINATOR_EDIT_OK` over a log: the route is always a measurement builder or a read agent.
  The event, pool and lane logs are the ones the session had computed task-time and lint figures from by hand; why the guard
  log and git's logs stand outside it no source says.
- **`unbriefed_edits` holds the coordinator's tree, not the subagent.** A builder dispatched through `make builder-brief` carries
  the `BUILDER-BRIEF` line and works in a pool tree; one briefed by hand edits the coordinator's tree. Judged at the edit, every
  such builder is seen, and a reader, making no edit, is never refused. A defined agent passes (`spec-amend` writes a spec in
  the tree by design), but `builder` dispatched with no brief line, which is held: it is a builder briefed by hand under a
  defined name. A subagent whose dispatch cannot be read passes too: a guard that cannot see the brief does not guess.
  `BUILDER_BRIEF_OK` is for an ad-hoc agent sent to edit the coordinator's tree that is no builder, its dispatch stating why;
  the session's open `COORDINATOR_EDIT_OK` permit passes the edit as it would the session's own.
  - Its limit: a subagent's shell writes (a redirect, `sed -i`) are not seen; only its Edit, Write and `NotebookEdit` are
    judged, the calls the hand-briefed builders it was drawn from made.
- **`scratchpad_reads` refuses the Read tool, not the reading.** The harness re-attaches what the Read tool read, not what a
  `cat` printed, so the main session reads a scratchpad file through Bash (`cat`, `sed -n`). A scratchpad file is one under
  `/tmp/claude-<uid>/<project>/<session>/scratchpad/`, of any session; a background task's output file and the directory
  itself are none. A subagent's Read passes: a builder
  reads its brief with the Read tool by design and ends at its report, never living through a compaction. `SCRATCH_READ_OK` is
  for an image, which only the Read tool shows.
- **`small_doc_edits`: a few lines of a doc are the session's to fix.** Filed straight onto `staging`, the edit meets the checks
  a builder's would. A spec or plan, a `plan/` part with them, is never one: it is the feature's contract, judged by
  `spec-fidelity`, and stays `spec_and_plan_writes`'. It holds `.md` files alone; why other doc files are left out no source
  says. Its size is counted on the old and new text an Edit states, at most
  `SMALL_LINES` (6) lines and `SMALL_BYTES` (1,200) bytes a side, both GUESS; past them, or with `replace_all`, which edits every
  match and not the one span its text states, the edit falls to `other_writes`. A generated file is one under `docs/generated/` or
  a feature's `archive/`, a `plan-done.md` or `tasks-done.md`, or one whose first five lines say `DO NOT EDIT`. A quotation is a
  `>` line or a span in straight, curly or corner quotes; one changed, added or removed is refused, and a fence put around one
  removes it. Its quotations are compared across the whole
  file before and after, each whitespace run made one space, so a rewrap changes none and a fragment of one or a span wrapped
  over lines is still seen; a quoted span pairs only within its paragraph, so a stray mark bars no edit pages away, and a quote
  in code is a command, not anyone's words: a code span's or fenced block's quotes and a straight-quoted value after `=`
  (`KEY="value"`, even in prose) are no quotation.
- **`archive_merge`: a hand merge of an archive breaks it.** An archive's parts and its `index.json` are cut by `make
  archive-split`, and a merge resolved by hand renumbers parts and can leave an `index.json` that is not JSON in a merge base,
  which stops the runners that read it. So a write under a feature's `archive/` is refused while a merge is in progress, and no
  escape passes it. Outside a merge an archive write is `other_writes`' like any other file's.
- **`edit_permit`: the Edit and Write tools carry no command to hold a token.** Their escape is stated in a Bash command, and so
  holds for a time, `PERMIT_SECONDS` (600, ten minutes, a GUESS), not for one call; `SCRATCH_READ_OK` opens the Read tool the
  same way. The token must be used, not mentioned: one inside quotes, a heredoc or a search pattern opens nothing, so a commit
  message or `grep` naming it grants no permit. `COORDINATOR_EDIT_OK` is for a write truly the session's: the repair of a
  conflict its own `CARRY_HERE_OK` carry left; never a code fix a round arbiter's ruling
  orders, which `code_writes` still sends to a builder.
- **`escapes_separate`: a carry's conflict repair states both.** The repairs after a carry are writes, a different act from the
  carry, so each escape counts its own, and the Read permit is not the edit permit's, nor the other way. A reason is two words or
  more, a bar set with no figure behind it.
