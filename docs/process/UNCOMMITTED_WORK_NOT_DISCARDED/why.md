Git keeps no copy of what a checkout or restore overwrites, so a mistake there cannot be taken back. The mistake that made the rule
was not a careless one: a session writes a command partly as prose, and the shell runs the prose.

- **`discard_refused`: judged by what git says of the file, not by the command's words.** Reverting a file is common, so only a path git
  reports as changed is refused. It covers checkout and restore.
  - `git stash` is left out, an option weighed and rejected in `history.md`.
  - No source says why `git reset --hard`, `git clean` and `git switch` are left out. All three pass.
  - Git is given 5 seconds to answer for each path. No source gives a basis for the figure, so it is a GUESS. With no answer in that
    time the command passes.
  - The code falls short of the rule: it passes a checkout on a line after another git command, one inside parentheses, one whose
    tree or path depends on a `cd` before it, a forced branch switch, a file named with no slash, dot or `--`
    (`git checkout Makefile`), and a checkout or restore with a git option other than `-C` before the subcommand
    (`git -c k=v checkout -- f`, `git --no-pager checkout -- f`).
- **`lossless_passes`: a refusal is worth its turn only where work would be lost.** Branch creation has a guard of its own
  (`docs/process/NO_LOCAL_BRANCHES/`).
  - The code falls short here too, refusing work that loses nothing: a mention after `echo`, in a heredoc's body, or in quotes after a
    `;`; the short flag `git restore -S`; and a file whose changes are all staged already, checked out from the index.
- **`merge_side_passes`: in a merge the two flags choose a side of a conflict.** That is the normal way to settle one, and a conflicted
  file's text is not the session's own edit, which is what the rule protects. Outside a merge there is no conflict to settle, so the
  line is drawn at git's own mark of one, `MERGE_HEAD`.
  - A changed file not in conflict stays protected: git does not skip it, but writes the staged copy over it, on its own path or
    under `.`, and the unstaged edit is gone.
  - The code falls short of the rule: during a merge it passes the two flags on any path, in conflict or not.
- **`tree_removal_refused`: a forced removal deletes the files with the tree.**
  - Untracked files count here, though a checkout leaves them alone, because a new file in the tree goes with it.
  - Ignored files do not count, an option weighed and rejected in `history.md`.
  - An unforced removal is refused too. Git refuses it on such a tree anyway, so nothing correct is stopped.
  - A path that is not the top of a worktree passes, since git itself refuses to remove it.
  - A worktree named by its unique last path components (`git worktree remove --force light2` from elsewhere) also passes, though git
    does remove it. The reason is not recorded.
  - The code falls short of the rule here too, by the same split as a checkout: it passes a removal on a line after another git
    command, inside parentheses, or by a path relative to an earlier `cd`.
- **`any_spelling_read`: a guard that knew only the bare word missed the same command by its path.** The name is compared whole, so
  `mygit` is another program. A git command inside a string given to a shell (`sh -c 'git ...'`) and a name the shell builds
  (`$GIT`) are not read; `history.md` has the count of each.
- **`escape_with_reason`: throwing work away on purpose is legitimate.** An experiment is reverted, or a script's half-written output
  dropped. The token stands in the command so that the choice is seen in the transcript. What counts as a reason, and as a use of the
  token, is `GUARD_ESCAPE_STATES_REASON`'s.
