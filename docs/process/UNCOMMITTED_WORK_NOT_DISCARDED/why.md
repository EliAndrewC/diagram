Git keeps no copy of what a checkout or restore overwrites, so a mistake there cannot be taken back. The mistake that made the rule
was not a careless one: a session writes a command partly as prose, and the shell runs the prose. One typed `git checkout --` on its
working file as a note, with words after it saying it was not run, and lost the task's changes.

- **`discard_refused`: judged by what git says of the file, not by the command's words.** Reverting a file is common, and restoring one
  nobody has touched costs nothing, so only a path git reports as changed is refused. It covers checkout and restore.
  - `git stash` is left out because a stash can be recovered.
  - No source says why `git reset --hard`, `git clean` and `git switch` are left out. All three pass.
  - Git is given 5 seconds to answer for each path. No source gives a basis for the figure, so it is a GUESS. With no answer in that
    time the command passes.
  - The code falls short of the rule: it passes a checkout on a line after another git command, one inside parentheses, one whose
    tree or path depends on a `cd` before it, a forced branch switch, and a file named with no slash, dot or `--`
    (`git checkout Makefile`).
- **`lossless_passes`: a refusal is worth its turn only where work would be lost.** Branch creation has a guard of its own
  (`docs/process/NO_LOCAL_BRANCHES/`).
  - The code falls short here too, refusing work that loses nothing: a mention after `echo`, in a heredoc's body, or in quotes after a
    `;`; the short flag `git restore -S`; and a file whose changes are all staged already, checked out from the index.
- **`merge_side_passes`: in a merge the two flags choose a side of a conflict.** That is the normal way to settle one, and a conflicted
  file's text is not the session's own edit, which is what the rule protects. Outside a merge there is no conflict to settle, so the
  line is drawn at git's own mark of one, `MERGE_HEAD`.
- **`tree_removal_refused`: a forced removal deletes the files with the tree.**
  - Untracked files count here, though a checkout leaves them alone, because a new file in the tree goes with it.
  - Ignored files do not count: a build directory would otherwise hold every removal.
  - An unforced removal is refused too. Git refuses it on such a tree anyway, so nothing correct is stopped.
  - A path that is not the top of a worktree passes, since git itself refuses to remove it.
- **`any_spelling_read`: a guard that knew only the bare word missed the same command by its path.** The name is compared whole, so
  `mygit` is another program. A git command inside a string given to a shell (`sh -c 'git ...'`) is not read: one such command was found
  in 71,565 calls.
- **`escape_with_reason`: throwing work away on purpose is legitimate.** An experiment is reverted, or a script's half-written output
  dropped. The token stands in the command so that the choice is seen in the transcript. What counts as a reason, and as a use of the
  token, is `GUARD_ESCAPE_STATES_REASON`'s.
