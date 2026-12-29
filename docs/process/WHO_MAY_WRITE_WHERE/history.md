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

## 2026-12-29: a build or a repository copy in `/tmp` is refused, and goes to the external drive (S2817)

- **Weighed**: a further attempt after S1827, not enough because nothing enforced the rule: the large place was named to a
  measurement's builder alone. Five builders of 532 put copies and target folders under `/tmp`, 11 GB in 26 minutes (2026-12-29, `du -sh /tmp/*`).
- **Taken**: the place is on the external drive while its marker is there, by the setting `builds-outside-at`, else where S1827 put it. Every
  brief names it, `scripts/gates/l7r-gate.sh` refuses a make in a copy or with a target folder under a task's `/tmp` name, and the landing clears it.
- **Rejected**: a target folder moved without a word, since the script that made it goes on reading the old path; a refusal of every
  copy under `/tmp`, since the suites' fixtures are copies in `mktemp` places; the guard reading a script's text for its target folder,
  which would refuse a page that quotes one.
- **Reopens**: a build or a repository copy of a builder's found in `/tmp`, or the drive's `scratch/` holding 100 GB or more (a GUESS).
