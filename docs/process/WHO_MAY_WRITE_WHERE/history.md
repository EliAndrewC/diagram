## A spec agent's commit: everything staged, or its own feature's paths (2026-12-01, 467 T32)

- **Weighed**: a spec agent's plain `git commit`, which takes everything staged, against a guard limiting a `spec-amend` or
  `spec-cycle` commit to its own `specs/<feature>/` paths, from several cycles running side by side in the coordinator's
  tree that day (346, 358, 463 and 467-474), with 0 of 85 spec-agent commits yet sweeping another's file (467 T32's line).
- **Taken**: the guard (commit 5314d32a67), for the reason why.md's `spec_commits_own_feature` gives; the refusal names the
  command that unstages a path staged by mistake, as 467 T32's line asks.
- **Reopens**: a spec agent's commit found carrying another cycle's file, or one refused that carried only its own.

## The review ledger: a cycle's pathspec commit, its own hunks, or its own file (2026-12-02, 467 T42)

- **Weighed**: the two routes 467 T42's line names for a cycle's pathspec commit of the one ledger, which carries the other
  cycle's uncommitted rows - staging only its own hunks, or each cycle its own ledger file merged at landing.
- **Rejected**: a ledger file a cycle, merged at landing: one ledger stays for every reader, with no merge at landing (commit
  ca1daa8920's decisions).
- **Rejected**: staging its own hunks in the shared index: that cannot be the commit itself, since a pathspec commit takes the
  working tree's text (commit ca1daa8920).
- **Taken**: its own rows alone, written by `make ledger-owed ... COMMIT=` in a private index and moved onto HEAD
  (commit ca1daa8920); the guard then refuses any git commit of the ledger by a spec agent, `ledger_by_tool` (why.md).
- **Reopens**: a cycle's rows lost or carried by another cycle's commit.

## A builder's writes: anywhere, or its own tree (2026-12-01, 470 T06)

- **Weighed**: a builder writing where its shell happens to stand against a guard refusing a subagent's Edit, Write or shell
  write outside the tree the pool's registry holds for its task, the scratchpad, `/tmp/l7r-check` and the common git
  directory's tooling state through the tooling's own commands left open (470 T06's line, part 3), from 66 of 128 landings
  taking the path for a tree with uncommitted work while builders shared the coordinator's tree, and 1 of the 11 since builders moved to worktrees, the mistaken
  landing whose uncommitted work was its task's own code.
- **Taken**: the guard, `builder_confined` (why.md; commit 56f48cd768); its replay of 2026-12-01's 260 builders' 4,753 writes
  refused 6, none a write into the coordinator's tree, and the fixes it found cut the wrongly refused to 2. The same commit
  opened these places from the start: `/dev/`, the common git directory's `l7r-handoffs/` and `l7r-reports/`, and, for the two
  refused writes the replay found to be fixtures, a fresh `mktemp` place no git tree holds.
- **Rejected**: opening `/tmp` by its prefix for those two fixtures, in place of knowing a `mktemp` place by its template: a
  `mktemp -p` place inside the coordinator's tree dirties it, and any other `/tmp` path has the scratchpad (commit 56f48cd768).
- **Reopens**: a builder's correct work refused, or a write landing outside its tree unrefused.

## The lane runner's headless builder: unseen, or confined (2026-12-02, 468 T92)

- **Weighed**: the guards keyed on a subagent's agent id, which a headless session has none of, against reading a session that
  carries `L7R_LANE_AGENT` and a `BUILDER-BRIEF` first prompt as a builder too (468 T92's line).
- **Taken**: read as a builder (commit 23ff85f6d2), so `builder_confined` holds the lane runner's builder as a dispatched one.
- **Reopens**: a builder the lane starts some other way, unseen.

## A builder's git write: judged by the path it names, or where git runs (2026-12-08, 477 T232)

- **Weighed**: judging a git write by the files it names, against judging it where git runs, from a builder's repro whose `cd`
  failed so that its `git add` and `git commit` ran three times in the coordinator's tree, the commits blocking every handout
  once filed (477 T232's line, ask:handouts-blocked-stray-test-commits).
- **Taken**: where git runs, an unsure `cd` counted as failed (commit cebe51ab85): why.md's `git_writes_placed`.
- **Reopens**: a builder's git write landing outside its tree unrefused, or a sure `cd` refused.

## A failed `cd`'s doubt, and a directory a file tool names (2026-12-18, 490 T73)

- **Weighed**: the rules' text narrowed to what the guard read, against the guard brought to the text, from the close-out's
  three disagreements (the drift verdict 490 T73 was filed on, as its plan section lists them): an `exit` in a group after `||` read as no stop, a directory a file tool names
  passed, and the brief's line opening shell writes the card gave it only for the Edit and Write tools.
- **Rejected**: the text narrowed for the first two: the first refuses a safe write, and the second passes `rm -r` of a
  directory of the coordinator's tree.
- **Taken**: the guard brought to the text for those two, `git_writes_placed` and `builder_confined` (why.md); for the third the
  text brought to the guard, `builder_confined`'s escape. An `if`, a loop or a `case` after a `cd` is left over-read, filed as
  490 T75.
- **Reopens**: 490 T75's fix, or a builder's safe write refused after a `cd` whose failure the command stops.

## A builder's scratch files in `/tmp`: refused, or its own opened (2026-12-20, 497 T81)

- **Weighed**: the brief giving a scratch file's prefix and no place, the guard refusing `/tmp` outside the scratchpad, against
  one place named by the brief and opened by the guard: 87 of the 93 writes refused outside the tree, in 56 of 60 tasks, were
  under `/tmp` with the builder's own prefix (494 T88).
- **Rejected**: the brief naming the scratchpad's path alone: it holds a session's id, which the brief's command does not know
  when a headless builder's session has yet to start. Also all of `/tmp`: a name that says no task is swept by no landing.
- **Taken**: `/tmp/<feature>-t<n>-*` for the brief's own tasks, `builder_confined` (why.md), in place of the 2026-12-01 entry's
  scratchpad for every other `/tmp` path; a landing sweeps it as it does the scratchpad's.
- **Reopens**: a builder's scratch refused still, or one task's files found written by another.

## A builder's `git revert`: passed unseen, or judged as a git write (2026-12-21, 490 T66)

- **Weighed**: `git revert` on neither of the guard's lists, so passed wherever it ran, as why.md then said, against its joining
  the subcommands `git_writes_placed` judges.
- **Rejected**: passed: it writes the tree and commits as `cherry-pick` does, which was judged already (490 T66's plan section).
- **Taken**: judged where git runs, `git_writes_placed` (commit a5a8ed54a9).
- **Reopens**: a builder's `git revert` in its own tree refused, or another subcommand that writes a tree found on neither list.

## A path built from shell variables in a loop (2026-12-21, 495 T72)

- **Weighed**: a write whose path goes on in what the guard cannot read, passed as before, against judged by its known start:
  495 T68's builder wrote four files so on 2026-12-20, unrefused, and was refused their deletion by plain path.
- **Rejected**: a line in the deletion's refusal saying where such a file goes: 497 T81 has since opened a task's own scratch, so
  what is left to refuse is a write that should not have passed. Also a path wholly unread refused: nothing says it lies outside.
- **Taken**: the known start judged as a plain path is, `builder_confined` (why.md). A replay of 19,639 builder shell calls
  holding a `$` or a backtick (2026-12-12 to 2026-12-21) found 195 such writes: 189 pass and 6 are refused, one a git write in another
  builder's tree, one in a `/tmp` directory outside the task's own scratch and four relative ones after a `cd` whose failure the
  command does not stop.
- **Reopens**: a builder's write in its own places refused by its start.

## One who-may-write-where decision, or three (2026-12-07, 481 T06, T09, T10, T20)

- **Weighed**: the make-only, builder-tree and coordinator-edit guards as three idents, as 481 T02's sort gave them, against one
  decision, the grouping the GM approved (481 request.md item 2; spec FR-003, which lets one guard serve two).
- **Rejected**: three idents alone: the sort's record gave no reason to depart from the grouping (481 T20, tier-review
  finding f354).
- **Taken**: both: the three guards' rows brought to this ident (481 T06, T09, T10), each guard keeping its narrower ident.
- **Reopens**: the three guards found not one decision, brought to spec-fidelity as an exception, as 481 T20's line asks.

## The old root CLAUDE.md's rows: which decision each covers (2026-12-07, 481 T16)

- **Weighed**: the rules of the builder-confine and spec-commit guards, which cited no ident when 481 T16 sorted the old root
  `CLAUDE.md`'s guard table, under this ident, against an ident of their own for either.
- **Taken**: this ident, as a builder writing only in its tree and a spec cycle committing only in its own feature are who may
  write where.
- **Reopens**: either guard's rules claimed by a narrower ident of their own.

## The guards' rows: kept here, or pointed to their narrower idents (2026-12-16, 485 T140)

- **Weighed**: keeping the three guard rows 481 T06, T09 and T10 moved here, of which the coordinator row
  recorded its rules a second time beside its narrower ident (485 T50's line), against card rules pointing to the narrower
  idents and the rules of the two guards no narrower ident holds written here.
- **Rejected**: keeping the rows: the coordinator row recorded its narrower ident's rules a second time (485 T50's line).
- **Taken**: the pointers `make_only`, `pool_trees` and `coordinator`, cited at each guard's file after its owner, and
  `builder_confined`, `git_writes_placed`, `spec_commits_own_feature` and `ledger_by_tool` as this ident's own.
  The builder-tree row's other rule, a kill reaching the lane's runner refused, left this card with the row: it is
  `LANE_STOPPED_BY_COMMAND`'s `kill_refused` (464 T89). No ruling on its leaving is recorded.
- **Reopens**: a narrower ident made for either guard, which takes its rules from this card.
- **Measurements**:
  - `results/2026-12-16T12-18-38Z/` - the two guards' firings by case since each was first logged and over the last 50
    landed tasks: `builder_confined` and `git_writes_placed` refused 985 writes (74 in the window) and were escaped 14 times
    (none in the window); `spec_commits_own_feature` and `ledger_by_tool` logged no refusal and no escape, so the trigger
    stands unmet.

## Document agents: in the coordinator's tree, or one of their own (2026-12-16, 477 T656)

- **Weighed**: a `spec-cycle`, `spec-amend`, `verdict-apply` or close-out committing in the coordinator's tree, as their briefs had
  it, or in a tree made for each dispatch.
- **Rejected**: the coordinator's tree: on 2026-12-16 git's lock collided there and commits were lost to a tree move, and the
  session's filings waited. The GM asked that its filing always be able to go on (`specs/477-lane-builder-followups/request.md`).
- **Taken**: a tree for each dispatch, `paperwork_own_tree` (why.md).
- **Reopens**: a document agent's commit lost, or the session's filing held up, in a tree the two shared.

## The rule on document agents' trees placed here (2026-12-25, 528 T54)

- **Weighed**: this ident or `COORDINATOR_ONLY_ORCHESTRATES` for `paperwork_own_tree`, which no card stated.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says what the session itself may write and file, not where an agent stands.
- **Taken**: this ident: the rule holds a writer to its own place, for the reason the others do.
- **Reopens**: a narrower ident made for the trees the tools make.

## The session's broad add over an agent's edit placed here (2026-12-25, S89)

- **Weighed**: this ident or `COORDINATOR_ONLY_ORCHESTRATES` for `swept.rs`'s refusal (477 T33), which no card stated.
- **Taken**: this ident, `agent_edits_not_swept`: it is `spec_commits_own_feature` seen from the other side, in the same guard. No behavior
  changed.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says what the session may do at all, not whose edit a commit takes.
- **Reopens**: an agent's uncommitted edit committed by the session, the guard silent.

## Paperwork trees measured in use (2026-12-25, S894)

- **Weighed**: the drop left to the session after each report, a Stop hook that asks for it, or the hourly disk sweep taking what was
  missed.
- **Rejected**: a Stop hook: it would cost a turn each time it spoke, to catch about one tree in eight.
- **Taken**: `paperwork_own_tree` as it stands, the drop the session's; the sweep of trees left standing filed as S1556. The entry
  above does not reopen: no commit was lost and no filing held up by a document agent in a shared tree after the change.
- **Measurements**: `docs/process/WHO_MAY_WRITE_WHERE/measurements/2026-12-25/standalone-s894-paperwork-trees/results.md` - the session's holds, five before
  and none after; lock collisions in the coordinator's tree, 3 before and 5 after, one of those a document agent's; a tree made in 21.5
  s at the median.
- **Reopens**: the entry above's trigger, or a paperwork tree dropped with work nobody had filed.

## A place for a builder's large scratch (2026-12-26, S1827)

- **Weighed**: S1582's replay trees took 10 GB of the main disk within the hour and left it at 18 GB free, `/diagram`'s disk at 104
  (S1827's line, whose measurement is not recorded). `/tmp` was the one place a builder's rules named.
- **Taken**: `builder_confined` opens `l7r-tmp-kept/builders/` in the common git directory for the builder's own tasks, and
  `scripts/container/builder/common.md` sends scratch of 1 GB or more there (a GUESS: one copy of the repository took 0.44 GB, 2026-12-26, `du -sh`).
- **Rejected**: a folder of its own, which no sweep empties; a folder in the main checkout's files, where a stray git command would
  stage into it; every scratch file moved there, since small ones do not fill a disk and a landing sweeps them in `/tmp`; a guard that
  measures what is written to `/tmp`, since the size is not known when the command starts. The check bundles and the search passes are S1208's.
- **Reopens**: a builder's scratch of 1 GB or more found in `/tmp`, or `l7r-tmp-kept/builders/` holding 20 GB or more (a GUESS).

## The drop's reason held to the floor of every escape (2026-12-26, S29)

- **Weighed**: `paperwork_own_tree`'s own floor of two words, a GUESS, against `GUARD_ESCAPE_STATES_REASON.reason_floor`.
- **Taken**: `reason_floor`: the drop loses unfiled work, and no source gives a basis for asking less.
- **Reopens**: a true reason to drop a tree refused for want of eight characters, once.

## 2026-12-28: what sent builders into the outside-tree refusal is taken away, and the rest has a budget (S2621)

- **Weighed**: a further attempt after 497 T81 and S1827, not enough because of a plain bug each time: a place was opened and what goes
  with it was not. S1827 opened the large scratch, and the `mkdir` of its folder and the removal of a copy's build folder were refused. A first
  look at this rule as one over 10 refusals a day (`GUARD_FIRINGS_LOGGED.refusals_budgeted`). The cause: the guard judged words and not
  what the command does. Taking it away; taking the rule out; or a budget.
- **Taken**: both the first and the last. No longer refused: the folder of the large scratch made; a copy's build folder; a `cd` to a
  directory that stands read as one that may fail; a Python program that only reads, read as a writer for a word in its strings or
  comments, for `errors='replace'` or for `__import__('os').path`; the task's own scratch name before a `.`; a write after a `cd` that may
  fail where the shell stood in no tree, a removal apart. Of the 199 refusals from 2026-12-22 to 12-28 that could be replayed, 126 pass now;
  of 12-28's 46, 31. Of the 73 left, 45 were needed, 9 touch the builder's own tree's tool state, and 19 were correct work: 10 a `cd` that
  `|| exit 1` makes sure, 9 filed as S2632. For the rest a budget: at most 0.1 a builder (a GUESS), 0.14 that day before and 0.04 after.
- **Rejected**: 10 a day kept, since a count a day grows with the builders at work, 340 on 12-28; the rule taken out, since a write to the
  lane's state or a shared `/tmp/x` harms another's work; a directory the same command makes read as standing, since that `mkdir` can fail.
- **Reopens**: over 0.1 a builder; or a write outside the tree that one of these readings let through.
- **Measurements**: `measurements/2026-12-28/s2621-outside-tree-refusals/results.md`.

## 2026-12-28: nine correct commands read as writes outside the tree, each form mended in its reader (S2632)

- **Weighed**: a first attempt at the nine that S2621 left aside: the readers followed neither `cd -` nor `$_`, took an escaped `>` for a
  redirect, ended a heredoc's body at `E"`, and took a Python program that only reads or names a log for its writer. Mending each where it
  is read, or a wider escape.
- **Taken**: each form read as bash or Python reads it (`unsure.rs`, `last_word.rs`, `split.rs`, `shape.rs`, `py_c.rs`).
  A log a Python program only reads or names is settled by where the program's writes land (`written_names`, by S1330's reader `lands.rs`).
  The two of 12-23 were no fault of this guard: main-tree's rewrite had changed them (`SESSION_WRITES_IN_OWN_TREE`, S2632). Of the 73
  refusals of 12-22 to 12-28 that S2621 left, 66 stand as logged, two of them that pair, which passes as typed. Of 9,900 builder commands
  that passed that week none is newly refused.
- **Rejected**: three more uses of a literal counted as reads, built and taken out at the plan review: S1330 had rejected one more use,
  and one of them let a write through (`p = """%s""" % R`, then `open(p, 'w')`). A `cd -` followed after a `cd` that may have failed, since it may go elsewhere; the place a program stands in left out where
  it is a file, built and taken out, since it hid main-tree's wrong rewrite.
- **Reopens**: a correct command refused in one of these forms; or a write outside the tree that one of these readings let through.
- **Measurements**: `measurements/2026-12-28/s2632-misread-commands/results.md`.

## 2026-12-28: a heredoc's end word behind blanks (S2656)

- **Weighed**: a further attempt after S2632, not enough because its test tried only what may stand behind the end word, never before it: the
  readers took any blanks there, where bash 5.3 takes tabs, and only for a `<<-`. The three patterns that S2632's line named, or every reader.
- **Taken**: every guard reader of a heredoc that had the fault, nine in all; the patterns of `shape.rs`, `python.rs` and `interp.rs`
  share the opener and the line's start as constants. Of 20,971 commands with a heredoc in three days' transcripts to
  2026-12-28 none held such a line (a scan of the outermost heredocs), so few commands, if any, read otherwise now.
- **Rejected**: the three patterns alone, since a write of a guarded file passed by the others' reading too; a body no line ends read
  to the text's end, as bash reads it with a warning, since what follows would then be hidden from every guard.
- **Reopens**: a command misread by where its heredoc ends.
