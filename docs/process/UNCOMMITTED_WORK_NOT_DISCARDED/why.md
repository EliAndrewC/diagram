Git keeps no copy of what a checkout or restore overwrites, so a mistake there cannot be taken back. The mistake that made the rule
was not a careless one: a session writes a command partly as prose, and the shell runs the prose.

- **`discard_refused`: judged by what git says of the file, not by the command's words.** Reverting a file is common, so only a path git
  reports as changed is refused. It covers checkout and restore.
  - The forms judged are `git checkout -- <path>`, `git checkout <path>`, `git restore <path>`, and `.` for the whole tree. Git is asked
    in the tree the command names.
  - `git stash` is left out, an option weighed and rejected in `history.md`.
  - No source says why `git reset --hard`, `git clean` and `git switch` are left out. All three pass.
  - Git is given 5 seconds to answer for each path. No source gives a basis for the figure, so it is a GUESS. With no answer in that
    time the command passes.
  - A `cd` before the command is followed. Where it leads to no directory there is, or to one only the shell knows (`cd $W`), the
    command is judged where the call itself runs, since a `cd` that fails leaves the shell there.
- **`lossless_passes`: a refusal is worth its turn only where work would be lost.** Branch creation has a guard of its own
  (`docs/process/NO_LOCAL_BRANCHES/`).
  - A file only deleted has no text of its own, and git holds the text that comes back. A staged edit under a deletion still counts,
    where the staged copy is written over too.
- **`merge_side_passes`: on a file in conflict the two flags choose a side.** That is the normal way to settle one, and a conflicted
  file's text is not the session's own edit, which is what the rule protects.
  - What git says of the file decides, not whether a merge is under way: git's index holds both sides until the file is added, whichever
    command left the conflict, so the side not taken can still be had.
  - A checkout from a commit (`git checkout HEAD -- <file>`) stays refused: it clears both sides from the index too, and after a patch
    applied over a moved file the builder's side may stand nowhere else.
  - A changed file not in conflict stays protected: git does not skip it, but writes the staged copy over it, on its own path or
    under `.`, and the unstaged edit is gone.
- **`generated_list_passes`: nobody writes a `refs.json`.** `make builder-checks` and the hand-in write it from the tree, so an old one
  put back costs nothing. No other generated file is named, since none was seen refused often (`history.md`). A worktree's removal does
  not ask this.
- **`tree_removal_refused`: a forced removal deletes the files with the tree.**
  - Untracked files count here, though a checkout leaves them alone, because a new file in the tree goes with it.
  - Ignored files do not count, an option weighed and rejected in `history.md`.
  - An unforced removal is refused too. Git refuses it on such a tree anyway, so nothing correct is stopped.
  - A path that is not the top of a worktree passes, since git itself refuses to remove it.
  - A worktree named by its unique last path components (`git worktree remove --force light2` from elsewhere) also passes, though git
    does remove it. The reason is not recorded.
- **`any_spelling_read`: a guard that knew only the bare word missed the same command by its path.** The name is compared whole, so
  `mygit` is another program. A name the shell builds (`$GIT`) is not read; `history.md` has the count. A string or a heredoc given
  to a shell is read, since that shell runs it. So is a script file that the same command writes and
  then runs. A script written by an earlier command is not read, though running it discards the same; no source says why.
- **`hand_in_work_kept`: a finished builder's work stood nowhere but in its tree until the hand-in's last step.** A hand-in may be
  refused or killed long before that, so the commit comes first and stands whatever stops it. It is made again at each run, so edits
  after a stop are in it.
  - The tree, its index and its branch are left as they were. A hand-in that stops says where the commit is; one that ends deletes it.
  - Where the commit cannot be made, the refusal gives git's own error. The builder mends what it names, as a repository with no commit
    of its own standing inside the tree, and runs the hand-in again.
  - Nothing is kept of a tree with no change, nor over paths still unmerged: those hold a conflict's markers, and the commit kept before
    them, with the work whole, stands. What the hand-in then does is its next step's: a first hand-in is refused over them, and one
    resumed after a conflict settles those a rule resolves and stops naming the rest.
- **`escape_with_reason`: throwing work away on purpose is legitimate.** An experiment is reverted, or a script's half-written
  output dropped. What counts as a reason, and as a use of the token, is `GUARD_ESCAPE_STATES_REASON`'s.
