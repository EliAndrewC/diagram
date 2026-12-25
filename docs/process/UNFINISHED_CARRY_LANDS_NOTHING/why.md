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
  says why it is left out. While `hand-in-base` is `staged`, another guard
  (`rust/guard/tree_rules/src/guards/no_branch_hooks/main_push.rs`) refuses a session's push to main, whatever state the tree is
  in.
- `finishing_command`: there is no escape because nothing a landing does over a stopped pick is right, and the way through is the
  printed command. A rebase or a mailbox apply is taken back (`git rebase --abort`, `git am --abort`);
  `HISTORY_NEVER_REWRITTEN` owns the pass its guard gives the rebase's command. The code falls short in one case: a refusal
  names at most 6 paths (a GUESS) and then "and <n> more", and those words stand inside the printed `git add` or `git restore`
  command too, so past 6 paths it does not run as printed. Name every path by hand there.
- `filing_spares_tick`: a tick stages the archive files it writes, so without the pass every filing after a tick was refused and
  the session had to commit by hand first. The pass stops at the archive files and the roll-over because neither is a commit
  somebody began: the archive files are the tick's own writes, and a roll-over changes no byte of its file as it reads. Any other
  staged path is refused as at a landing. In the landing and the push nothing is spared; no source says why.
- `carried_by_command`: a hand cherry-pick that stops on a task list conflict can be left unfinished. The rule covers a commit
  moved from a builder's worktree by hand; the hand-in applies its commit itself, by the same conflict rules. One carry takes one
  commit: a builder with several is carried one `COMMIT=` at a time, the oldest first. This decision's own code refuses no hand
  `git cherry-pick`: the rule is an instruction, with no escape of its own, and only a pick left unfinished is refused, by
  `unfinished_refused`. In the coordinator's tree `COORDINATOR_ONLY_ORCHESTRATES.carries` refuses the main session a
  `git cherry-pick` or `git merge` of a revision, and `make carry` too; `CARRY_HERE_OK` is that rule's escape, for a carry that neither
  a builder's hand-in nor the landing lane can make.
- `conflict_ruled_or_stopped`: a wrong merge of code is worse than a stop, so any other conflict stops even where a person could
  merge it. Tasks built side by side meet most where both added lines at one place of the task list, and both are wanted. The
  code does more than the rule, a fault that is filed: it also resolves conflicts in plans, the GM's requests, generated files,
  prose, whole blocks added at one place and line-per-record files, and settles a ticked task line against an edit of it. The
  opening comment of `rust/gate/crates/land_carry/src/carry.rs` lists every case. So a carry can end with such a file merged where the
  rule would stop; its last line names each file it resolved and how. After a stop, resolve the files it names, `git add` them
  and run the command it printed; until then `unfinished_refused` holds the landing.
- `carry_verified`: exit 0 is a commit carried and verified or one HEAD already holds, 2 a refusal or a stop, 1 a failed check,
  which names each file that is missing. After exit 1 nothing is taken back: a pick that was committed stays in HEAD, and the ref
  a builder's commit is kept under is not deleted. There is no escape. Where `make land` ran the carry, it stops before anything
  lands and says the step: finish by hand what the carry names, run `make carry COMMIT=<sha>`, then land again. A `make carry` run
  by hand names what failed and prints no step. A file counts as held where HEAD already has the commit's change to it, or where
  the base deleted it and the resolution kept it deleted, since neither loses work. Spec files are left out of the question; no
  source says why. A hand-in's apply leaves its own paths staged by design.
