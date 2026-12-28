A cherry-pick that stops on a conflict in a task list leaves the code staged and uncommitted. The tree's last commit then lacks the
code, while its task can already be ticked, so a landing puts the tick on main without the work.

- `unfinished_refused`: the states are the ones git can leave such work in. A pick or revert of several commits paused between two of
  them is read from git's list of the commits still to come, because the status is clean then and no other mark stands. The marks are
  read in the tree's own git directory, so a linked worktree's are found too. A staged change with nothing in progress is refused
  because the project's own commands stage and commit in one step and a builder is told never to stage: a staged change is a commit
  somebody began. The rule stops at the index. Changes that are not staged are not its concern; the push refuses those with a line of
  its own.
- `asked_first`: a landing may commit on its way, and a `git commit` while a cherry-pick or merge stands concludes it with
  whatever is staged. So the question comes before every other check and alone, and a tree with a second fault hears of that one
  on the next try. It costs 0.06 s a landing or push (measured 2026-11-26, three runs). One copy of the check serves the three
  commands and the carry, which asks it before it picks. The three are the project's landing doors, as the plan section behind
  `history.md`'s first entry has it: every landing door asks. A `git push` typed by hand is not reached, since the check runs inside those commands; no source
  says why it is left out. Another guard
  (`rust/guard/tree_rules/src/guards/no_branch_hooks/main_push.rs`) refuses a session's push to main, whatever state the tree is
  in.
- `finishing_command`: there is no escape because nothing a landing does over a stopped pick is right, and the way through is the
  printed command. A rebase or a mailbox apply is taken back (`git rebase --abort`, `git am --abort`);
  `HISTORY_NEVER_REWRITTEN` owns the pass its guard gives the rebase's command. The code falls short in one case: a refusal
  names at most 6 paths (a GUESS) and then "and <n> more", and those words stand inside the printed `git add` or `git restore`
  command too, so past 6 paths it does not run as printed. Name every path by hand there.
- `filing_spares_tick`: a tick stages the archive files it writes, so a filing after a tick would otherwise be refused for the
  project's own writes. An archive file is known by its path alone: a feature's `plan-done.md`, its `tasks-done.md` or anything under its
  `archive/`, so one staged by hand passes too. The pass stops at the archive files, the roll-over and a withdrawn task's move because none is a commit
  somebody began: the archive files are the tick's own writes, a roll-over changes no byte of its file as it reads, and the move is
  what `make task-withdraw` did, known by the closed file's `withdrawn` field. Any other
  staged path is refused as at a landing. In the landing and the push nothing is spared; no source says why.
- `carried_by_command`: a hand cherry-pick that stops on a task list conflict can be left unfinished. The rule covers a commit
  moved from a builder's worktree by hand; the hand-in applies its commit itself, by the same conflict rules. One carry takes one
  commit: a builder with several is carried one `COMMIT=` at a time, the oldest first. This decision's own code refuses no hand
  `git cherry-pick`: the rule is an instruction, with no escape of its own, and only a pick left unfinished is refused, by
  `unfinished_refused`. In the coordinator's tree `COORDINATOR_ONLY_ORCHESTRATES.carries` refuses the main session a
  `git cherry-pick` or `git merge` of a revision, and `make carry` too; `CARRY_HERE_OK` is that rule's escape, for a carry that neither
  a builder's hand-in nor the landing lane can make.
- `keyed_files_by_key`: a tool sorts or appends the records it writes, so two builders' records meet at neighboring lines and git's text
  merge stops though neither side touched the other's. After a rule stops no text merge runs, because it can join two sides' changes of
  one record, in different lines of it, into a record neither wrote. A builders' step is the exception, merged field by field: its reader's verdict holds
  the digest of the answers it judged, so one that the merged row no longer bears out counts as none given. A claim both sides answered takes the later answer safely: a row
  holds the fingerprints of the code and decision it was judged at, so one the merged tree moved past reads as owed.
- `conflict_ruled_or_stopped`: a wrong merge of code is worse than a stop, so any other conflict stops even where a person could
  merge it. Tasks built side by side meet most where both added lines at one place of the task list, and both are wanted. The
  code of `make carry` asks those rules alone (`rust/gate/crates/land_carry/src/carry/decided.rs`): it commits what they wrote, and nobody
  reads the merge first. A file of git's `union` merge is no conflict to git, and stops a pick only because the carry turns that driver
  off to merge the review ledger by its rows. The hand-in, the filing and the taking of main resolve more kinds, by the coordinating session's ruling
  of 2026-12-25: 1,737 of 4,821 hand-in applies had resolved a conflict, and a stop on each would hold the landings. The kinds stand because past
  applies showed no lost or doubled work in them, save one edit of a task line whose cause was mended the day after. Prose changed on both
  sides is not among them: merged word by word, it lost an edit once, since a change both sides made was made once though only one of them
  was right. No past apply of a checks brief or of the reviewer's notes was on the log to look at. These kinds stand each alone, so their place is
  no choice: an entry of a history, a finding on an audit page, a row naming a file, a note, a variable's name. A section of any other page is not such. The opening
  comment of `rust/gate/crates/land_carry/src/carry.rs` lists every case. After a stop, resolve the files it names, `git add` them
  and run the command it printed; until then `unfinished_refused` holds the landing.
- `carry_verified`: exit 0 is a commit carried and verified or one HEAD already holds, 2 a refusal or a stop, 1 a failed check,
  which names each file that is missing. After exit 1 nothing is taken back: a pick that was committed stays in HEAD, and the ref
  a builder's commit is kept under is not deleted. There is no escape. Where `make land` ran the carry, it stops before anything
  lands and says the step: finish by hand what the carry names, run `make carry COMMIT=<sha>`, then land again. Each
  refusal prints the way on. It says first when nothing is owed, since the same check has refused right resolutions at a hand-in
  (`dropped_change_named`), and a change written in twice would be worse than the refusal. A file counts as held where HEAD already has the commit's change to it, or where
  the base deleted it and the resolution kept it deleted, since neither loses work. A file the work moved is followed back to the path the
  base deleted, and is held where its copy changed only paths; with any other change it is refused. Spec files are left out of the question; no
  source says why. A hand-in's apply leaves its own paths staged by design.
- `dropped_change_named`: `carry_verified` reads a file whose change is missing as dropped, and a right resolution can look the same
  as a careless one that took the base's side whole. No reading of the lines tells them apart, so the one who resolved it names the
  reason, and each name is checked:
  - `MOVED=` is for code the base moved to another file, the change laid there. The file named must be one of the work's own and
    the other must stand changed in the tree.
  - `REVERTED=` is for code the base has taken out since the work began. The commit named must say it is a revert and must have taken out
    a line that the work's change stands on. The refusal names such a revert itself; the change is then filed as a task, for the return
    of the code it belongs to.
  - `RULED=` is for a change the base already holds in a form of its own. The round arbiter's ruling must be `continue` or `accept`,
    and only the files its own words name are waived, by their path or its last two components or more: the waiver is the arbiter's, not
    the builder's. A bare file name waives nothing, being too loose to scope a waiver; two is the form the first such ruling wrote, a
    choice and not a measurement. The commit's message names the ruling.

  Every other check of the hand-in still runs. Without these ways through, such work could only be committed onto `staging` by hand,
  past all of those checks. `make carry` takes none of the three; no source says why. Files
  under `specs/` are left out as `carry_verified` leaves them out.
- `archived_section_wins`: a tick archives a finished section on one branch while the other still holds it open, which is ordinary,
  and a stop there holds every later merge of the two until a person settles it. The edit is kept where the section now stands.
  It covers every merge of a plan by section: the carry, the hand-in, the filing, the promotion and the pull of `main`. The side whose
  archive holds more copies of the heading archived it; with equal counts neither did, and the rule does not apply. A part that says
  the same is left alone, and where both sides changed the words in one place the open side's stand, since that copy went on changing
  after the tick. There is no escape. The merge still stops where no archive part holds the section, or one part holds its heading
  over two different texts: mend the part, then merge again.
- `branch_merges_ruled_alike`: git compares lines, and two task blocks are alike enough that it can lay one of them twice and report
  no conflict; the doubled task id then holds `develop`. A tick beside a filing is a conflict to git though the two have nothing
  to do with each other. So the tools' own merges ask by block and by section. Two different copies of one block are left, because
  no rule can choose between two edits. It covers the merge under `staging` of what goes onto `develop`, a filing's lay onto
  `develop` and the promotion's merge with the filings `develop` took meanwhile. A few other record files have a rule there (the
  archive's index and parts, a `refs.json`, words or lines one side only added); code has none, and no source weighs one for it. An id that
  a side already held twice is not this merge's doing and is left standing. What follows a merge not made is `FILING_STRAIGHT_TO_DEVELOP`'s:
  `waits_where_it_would_break` for a filing, `green_promoted_over_filings` for a promotion. There is no escape, and nothing needs
  doing: the refusal names the path, and the work is taken up again without anyone's step.
