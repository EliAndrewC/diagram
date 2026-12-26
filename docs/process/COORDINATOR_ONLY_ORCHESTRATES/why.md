The coordinating session's context is the one every dispatch, every review round and every exchange with the GM passes through.
Each spec it drafts, file it edits or carry it runs by hand spends that context on work an agent or a builder does as well in its
own, and fills the GM's view with diffs where he expects dispatches and answers. So the session hands the work off.

- **`main_session_alone`: a subagent is who the work goes to.** The hook tells the main session by the payload's missing
  `agent_id`, as the pool-idle and context-cap guards do. A session the lane's runner started is the lane's agent, not the GM's
  coordinator: it talks to no GM and works headless, so the rules kept for the GM's coordinator pass it. So does a session whose
  own first prompt holds a `BUILDER-BRIEF` marker, a builder dispatched as a session of its own: it does the work the coordinator
  hands off. A brief that comes in a later prompt passes nothing, since the coordinator's first prompt is the GM's.
- **`pool_required`: a session with no builders has nobody to hand the work to.** The rule would only block it.
- **`spec_and_plan_writes`: a spec or plan is the `spec-cycle` agent's, from draft to FAITHFUL.** The loop of draft, review and
  apply spends the agent's context, and the session gets back one line. The rule names `spec.md`, `plan.md` and the
  `plan/` parts alone: a dated `spec-<date>.md` beside the spec is `other_writes`', open to a small doc edit; why the line
  stops at those names no source says.
- **`code_writes`: code is a builder's.** It holds every file under `rust/` and `scripts/`, their docs among them, as the rule
  was first drawn; why it stops at those two, leaving a `Makefile` or `tests/hooks/` to `other_writes`, no source says.
- **`other_writes` lists what the session keeps, not what it may not write.** Its own files are few and stable; every other file
  goes to a builder (`make builder-brief`), and the refusal names the task that automates each hand fix it used to make. Each kept
  file is a record the session writes as the GM's coordinator: a task filed in `tasks.md` or a file of its own, a feature's or a
  standalone one, the GM's words appended to
  `request.md`, a process reviewer's note in the reviewer notes, the coverage ledger and the rulings `make coverage-checked`
  writes on them in its tree, a ledger row in the review ledger's month files, and the records its filing or a procedure names it
  the writer of: a queue line in a feature's `queue.txt` or the standalone tasks' and a conversion's run figures under
  `docs/records/measurements/<date>/citation-trials/` and in `docs/process/audits/citation-trials.md` or a file of its own under
  `docs/process/audits/citation-trials/` (each an escape before; history.md). One kept file is no record: the status line's
  format, `docs/settings/status-line.jinja`, whose words the GM changes by asking the session. A part a split file is cut into is
  kept as the whole file is. The list stops there because it grows only when a file the session's own make targets write in its
  tree, or a record its filing or a procedure names it the writer of, is found refused, or the GM's words give it one; any other
  file is a builder's. A Bash command's writes are judged as an Edit's: a redirect, `sed -i`, `tee`, `cp`, `mv` and the other file
  tools, and the files a Python program's literals name. The write rules hold the tree's working files alone: the git directory
  (the records and reports its make targets write, a builder's report), a scratchpad, a pool tree's files and the main checkout
  are no file of the tree. The tree is the coordinator's tree the builder pool's registry names; a write naming the main checkout
  is `SESSION_WRITES_IN_OWN_TREE`'s (`docs/process/SESSION_WRITES_IN_OWN_TREE/`). Why the write rules stop at the tree's working
  files no source says.
- **`filings_own_files`: what the session may write and what it commits are one list.** The kept list is one shared list
  (`l7r_paths::coordinator`) that the guard and `make file-staged` both read, so a filing commits only the session's own files and
  the paths `FILES` names, and an agent's half-written draft standing in the tree is left there, named, not swept into it. What
  the session's own make targets write in its tree is the session's too, so a filing also takes it: the plan sections `make
  task-add` wrote, a feature's report and its `report/` parts, the done rows of arbiter fixes a landing appended, the tick's staged
  archive writes and the `refs.json` the filing regenerates. A kept file newly opened under `docs/` (a part of the reviewer notes,
  a trial's paragraph) goes in too, since the page filed beside it links it; one under `specs/` waits for `FILES`, as it may be an
  agent's draft. A ruling's own filing commits its row alone. That `refs.json` is taken so that the copy on `staging` is current
  and no batch is refused on a stale one (the develop handout's filing too); an ident whose directory holds a change the filing
  does not commit has it written from a clean checkout of HEAD, so a draft never enters it. A file is taken only where that is its
  only change; one holding any other change is left, named. A staged path not the tick's refuses the filing whole, naming it. The
  rule holds any filing made in the coordinator's tree or in a paperwork dispatch's, whoever runs it (the session, or a headless
  `tier-cycle` filing its commits by `COMMITTED=1`). A paperwork tree (`make paperwork-tree`) is made for one agent that drafts or
  files, so that it commits and files from there while the session's tree stays free for the session's own filings. The
  rule asks which tree and not who: the gate cannot tell sessions apart, only a hook's payload can (history/01.md, `carries`'
  entry), so it judges by tree. A builder's tree is refused and sent to `make builder-done`, its hand-in.
- **`task_filed_at_once`: a task's stub must reach `staging` before its builder does.** `make file-staged` commits a `plan.md`
  only where the new tasks' sections are its sole change, so beside any other change of the plan the box went and its stub stayed.
  The builder, briefed off `staging`, wrote its section with no stub there, and the stub landed beside it later, to be merged by
  hand. Filed together, they leave the builder's section the stub's place to take. Where a step fails it exits 1, naming the `make
  file-staged` that finishes the filing. The task's own lines are laid onto the last commit, so another writer's uncommitted edit
  of the same files stays in the tree; the filing then sends that commit, and with it any earlier one not yet filed. It stops at
  the trees `make file-staged` files from: a builder's own filing goes with its hand-in.
- **`long_calls_leave_turn`: while a foreground call runs, the GM's question waits behind it.** How long was the session's own
  choice of `timeout`, call by call. Past its `timeout` Claude Code moves a call to the background, still running, and wakes the
  session at its end, so a lowered one loses no work. In the background a `timeout` is instead how long the call may live, so a
  `SLOW` target's is dropped. `SLOW` (`file-staged`, `task-add`, `prioritize`, `owe`, `wait-for`) only saves the known-slow ones
  the wait up to the cap; no source gives a figure for how slow each is. A call in the background already is left as it stands.
  The cap, `FOREGROUND_S` (5 s), is a GUESS, the GM's own figure, to be tuned by trying. The guard's notice says to go on and not
  run the call again. It is said once until the cap changes or a compaction forgets it, and at each `SLOW` call. Who the session
  is, `main_session_alone` and `pool_required` say: a builder's checks are held in its foreground, so it passes.
- **`hunt_handed_over`, `busy_day_filed`: told to hand work over, the session went on by hand.** Each command of its own that ends in
  the background wakes it again, and the GM's question waits. The refusal prints a filing whole, because each field it lacked cost a try.
  A batch counts once, so that batching never costs. A day's rates rise with the tasks landed too, so its task asks first whether they are
  wrong. The figures: `docs/records/measurements/2026-12-25/standalone-s1780-by-hand/results.md`.
- **`ends_own_sessions`: ending what it started is part of orchestrating, and a request for leave leaves the work waiting.** The
  session had made itself a rule against it, after once ending its own process by a parent pid it had looked up. Hence what is
  read first: the tree and the command line say whose a process is, where a pid does not. It stops at what the session started,
  since the others are not its work. Which signals can take the whole container down is `CONTAINER_KILL_REFUSED`'s.
- **`git_discards`: a discard brings no text the session wrote.** A git discard puts the committed text back and writes nothing
  new: `checkout [HEAD] -- <paths>`, a sole `checkout <path>` whose path is on disk (a branch named like a held file is read as
  that file, a rare misreading), or `restore` from no source or `HEAD`. A conflict's side (`--ours`, `--theirs`, `-m`), another
  revision's text (`restore --source=<rev>`, `checkout <rev> --`) or a patch brings text the session chose, so it is a write. Only
  `other_writes` lets a discard through; a discard of a spec or code file is a git write `spec_and_plan_writes` or `code_writes`
  still holds. The line is drawn there because the discards the session was found making were all of files `other_writes` holds; a
  spec's or code file's discard stays refused as the rule first built it.
- **`carries` treats `git merge` and `git cherry-pick` as `make carry`.** Each is the same carry by another command, and the
  hook, which tells the main session apart (`main_session_alone`), judges it. Only one naming a revision carries; the flags
  that pass end or finish a carry already begun. A carry is a builder's hand-in (`make builder-done`) or the landing lane's; a
  sync with main is `scripts/sync-with-main.sh sync-in`. `CARRY_HERE_OK` is for a carry neither can make. The line is drawn
  at those two because they were the carries the hook was found missing: 37 merges in one night wrote 431 held paths with no
  escape (the 2026-11-29 run, history/01.md). A `git pull` is no carry and `git_writes` does not read it: none of the 4 pulls
  counted on 2026-11-30 wrote a held file. A `git am` is no carry and is not read either; no source gives why. A `rebase` or
  `pull --rebase` is refused to every session as a history rewrite (`HISTORY_NEVER_REWRITTEN`), so it needs no rule here.
- **`git_writes`: a git write of a held file is that file written.** It is judged as an Edit of the paths it names, and goes the
  route that file's Edit would (`spec-cycle` for a spec or plan, `make builder-brief` for the rest): a `checkout <rev> -- <paths>`
  or `restore` by its paths (a write to the index alone, `restore --staged`, writes no working file and passes), a directory as
  held where a held file can lie under it, an `apply` by its patch's `---`/`+++` paths (but `--check`, `--stat`, `--numstat`,
  `--summary` and `--cached`, which pass), and `stash pop` or `stash apply` as a write of the whole tree, which `code_writes`
  holds, since a stash names no path. A patch the hook cannot read (a variable, a missing file) is a write of the whole tree, held
  by `code_writes`. Not read: `pull`, `reset`, `revert`, `clean`, `switch` and a whole-tree `checkout`. A patch the same command
  writes (`git diff -- <files> > p; git apply p`) does not exist when the hook runs, so it is read by the diff's files: a free
  file's diff and apply passes, a held file's is refused; one whose paths it cannot vouch for (an appended `>>`, another `-p`
  strip, `--directory`, a glob or braces) is a write of the whole tree. A patch on stdin is not seen, as below.
  - Its limit: a write a program makes inside itself, whose paths no word of the command names (`make` and its recipes, a script
    run by name, a patch on stdin, a formatter, a whole-tree sync), is not seen; seeing it means running the program's logic in
    the hook on every call. Nor is a path only a shell variable or a computed Python expression names, or a Python literal naming
    a file not yet on disk.
- **`log_scripts` counts commands, not intent.** A one-line read of a log is the session's; a script over one (an interpreter, a
  loop, a third command) is a measurement and goes to a measurement builder or a read agent whose context it spends, the line
  drawn at `ONE_LINE_COMMANDS` (2, a GUESS). The count is of one pipeline: two pipelines reading the logs
  (`tail -n 50 <log>; wc -l <log>`) are refused however short, since each read adds a figure the session puts together; a
  width cut (`cut -c`, `head -c`) is not counted, since it shows the same read, and a log only named, not read by a path, is
  no read, but for a command that runs an interpreter and names a log anywhere, read as the program's own text may open it. No
  case is named for `COORDINATOR_EDIT_OK` over a log: the route is always a measurement builder or a read agent.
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
  itself are none, why no source says. A subagent's Read passes: a builder
  reads its brief with the Read tool by design and ends at its report, never living through a compaction. `SCRATCH_READ_OK` is
  for an image, which only the Read tool shows.
- **`small_doc_edits`: a few lines of a doc are the session's to fix.** Filed straight onto `staging`, the edit meets the checks
  a builder's would. A spec or plan, a `plan/` part with them, is never one: it is the feature's contract, judged by
  `spec-fidelity`, and stays `spec_and_plan_writes`'. It holds `.md` files alone; why other doc files are left out no source
  says. Its size is counted on the old and new text an Edit states, at most
  `SMALL_LINES` (6) lines and `SMALL_BYTES` (1,200) bytes a side, both GUESS; past them, or with `replace_all`, which edits every
  match and not the one span its text states, the edit falls to `other_writes`. A generated file is one under `docs/generated/` or
  a feature's `archive/`, a `plan-done.md` or `tasks-done.md`, or one whose first five lines say `DO NOT EDIT` (five a GUESS;
  the generator `make_docs.rs` marks its first); a pool map's notes are any file under `pool/`, which the engine reads, and a
  test fixture any under a `fixtures` directory, which a test reads. A quotation is a
  `>` line or a span in straight, curly or corner quotes; one changed, added or removed is refused, and a fence put around one
  removes it. Its quotations are compared across the whole
  file before and after, each whitespace run made one space, so a rewrap changes none and a fragment of one or a span wrapped
  over lines is still seen; a quoted span pairs only within its paragraph, so a stray mark bars no edit pages away, and a quote
  in code is a command, not anyone's words: a code span's or fenced block's quotes and a straight-quoted value after `=`
  (`KEY="value"`, even in prose) are no quotation.
- **`archive_merge`: a hand merge of an archive breaks it.** An archive's parts and its `index.json` are cut by `make
  archive-split`, and a merge resolved by hand renumbers parts and can leave an `index.json` that is not JSON in a merge base,
  which stops the runners that read it; the split writes the parts and the index whole. `make file-staged`, stopped on a
  conflict under a feature's `archive/`, names the same route, for any filing in the tree as `filings_own_files` holds. The
  line is drawn at a merge because the 2026-12-12 breakage was a merge. A cherry-pick's archive conflict shows no
  `MERGE_HEAD`, so its repair passes by `conflict_repairs`; a `git pull` that stops on a conflict
  leaves `MERGE_HEAD`, so this rule holds it. Outside a merge an archive write is `other_writes`' like any other file's.
- **`edit_permit`: the Edit and Write tools carry no command to hold a token.** Their escape is stated in a Bash command, and so
  holds for a time, `PERMIT_SECONDS` (600, ten minutes, a GUESS), not for one call; `SCRATCH_READ_OK` opens the Read tool the same
  way. The permit opens the Edit and Write tools alone; a shell write states the token in its own command. The token must be used,
  not mentioned: one inside quotes, a heredoc or a search pattern opens nothing, so a commit message or `grep` naming it grants no
  permit. `COORDINATOR_EDIT_OK` has one known case: a clean held file that a conflict's repair must
  change beside the conflicted ones. For any other write `spec_and_plan_writes`, `code_writes`,
  `other_writes` or `git_writes` holds, no case is known: the route is the agent or a builder, a code fix a ruling orders
  included.
- **`tip_takes` and `conflict_repairs`: what the tools ask passes by its own rule.** These merges (`make file-staged`'s of
  `staging`, sync-in's of `develop`, `make procedure-take`'s) and their conflicts' repairs are routes the tools themselves name,
  so they are no misuse for the escape count to record. A merge of an integration branch puts nothing on any branch but the tree's
  own, so it is no carry; it is read by the revision's name, which the routes print, so a sha or any other ref is a carry still. A
  conflicted file's repair finishes a merge already passed or escaped, so it owes no second reason; git's own unmerged list says
  which files, and one clean held file beside them is refused as before. An archive's conflict stays `archive_merge`'s.
- **`escapes_separate`: each token opens its own rules alone.** A carry, a write and a scratchpad Read are different acts, so each
  escape counts its own. After a carry a repair of files git lists as unmerged needs no token (`conflict_repairs`); a clean held
  file written beside them needs `COORDINATOR_EDIT_OK`, whatever the carry stated. The floor of a reason is
  `GUARD_ESCAPE_STATES_REASON.reason_floor`'s, two words and eight characters, a ruling and not measured. The guard log's
  `escaped` is a held call passed, so a token on a kept file, a `git add` or the `true` that opens a permit is recorded `passed`;
  each held edit or Read the permit passes is an escape of its own.
