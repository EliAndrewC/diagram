A cherry-pick that stops on a conflict in a task list leaves the code staged and uncommitted. The tree's last commit then lacks the
code, while its task can already be ticked, so a landing puts the tick on main without the work. That happened after two earlier
landings had run over unfinished carry-overs.

- `unfinished_refused`: the states are the ones git can leave such work in. A pick or revert of several commits paused between two of
  them is read from git's list of the commits still to come, because the status is clean then and no other mark stands. The marks are
  read in the tree's own git directory, so a linked worktree's are found too. A staged change with nothing in progress is refused
  because the project's own commands stage and commit in one step and a builder is told never to stage: a staged change is a commit
  somebody began. The rule stops at the index. Changes that are not staged are not its concern; the push refuses those with a line of
  its own.
- `asked_first`: a landing may commit on its way, and a `git commit` while a cherry-pick or merge stands concludes it with whatever
  is staged. So the question comes before every other check and alone, and a tree with a second fault hears of that one on the next
  try. It costs 0.06 s a landing or push (measured 2026-11-26, three runs). One copy of the check serves the three commands and the
  carry, which asks it before it picks.
- `finishing_command`: there is no escape because nothing a landing does over a stopped pick is right, and the way through is the
  printed command. A rebase or a mailbox apply is taken back (`git rebase --abort`, `git am --abort`), a rebase because this project
  rewrites no history; `HISTORY_NEVER_REWRITTEN` owns the pass its guard gives that command. The code falls short in one case: a refusal
  names at most 6 paths (a GUESS) and then "and <n> more", and those words stand inside the printed `git add` or `git restore`
  command too, so past 6 paths it does not run as printed. Name every path by hand there.
- `filing_spares_tick`: a tick stages the archive files it writes, so without the pass every filing after a tick was refused and the
  session had to commit by hand first. A staged roll-over that leaves its file reading the same passes too. Any other staged path is
  refused as at a landing, and in the landing and the push nothing is spared.
- `carried_by_command`: a hand cherry-pick is what was left unfinished each time. The rule covers a commit moved from a builder's
  worktree by hand; the hand-in applies its commit itself, by the same conflict rules. One carry takes one commit: a builder with
  several is carried one `COMMIT=` at a time, the oldest first.
- `conflict_ruled_or_stopped`: a wrong merge of code is worse than a stop, so a file with no rule stops even where a person could
  merge it. Tasks built side by side meet in the same few files, and each kind of those has its rule: task lists, plans, the GM's
  requests, the review record, generated files, prose, whole blocks added at one place and line-per-record files. The opening comment
  of `rust/gate/crates/land_carry/src/carry.rs` lists them. After a stop, resolve the files it names, `git add` them and run the command it
  printed; until then `unfinished_refused` holds the landing.
- `carry_verified`: exit 0 is a commit carried and verified or one HEAD already holds, 2 a refusal or a stop, 1 a failed check, which
  names each file that is missing. A file counts as held where HEAD already has the commit's change to it, or where the base deleted it
  and the resolution kept it deleted, since neither loses work. Spec files are left out of the question; no source says why. The form
  a hand-in uses commits nothing, so there the staged paths are its own and fail nothing.
