Uncommitted work is not lost: a git command that would discard it is refused, and a hand-in commits it first

- `discard_refused`: a `git checkout` or `git restore` that would discard uncommitted changes in a tracked file is refused, the files
  named: `git checkout -- <path>`, `git checkout <path>`, `git restore <path>`, `.` for the whole tree, or a forced
  `git checkout -f <branch>` over changed files. Git is asked about each path, in the tree the command names. Commit the
  work first; or, where the command was only a note, write it without the checkout.
- `lossless_passes`: a clean file; an untracked file; a file whose changes are all staged, checked out from the index; a branch switch
  that is not forced, or a branch creation; a `--staged` restore that leaves the working file alone; and a command only mentioned all
  pass.
- `merge_side_passes`: while a merge is in progress, `--ours` and `--theirs` pass on a file in conflict, named or reached by `.`. Where
  they would discard changes in a file not in conflict they are refused, as are a plain checkout of a changed file and the two flags
  outside a merge.
- `tree_removal_refused`: `git worktree remove`, forced or not, of a worktree holding modified, staged or untracked files is refused,
  with the command that commits them. A clean tree passes, and so does one holding only ignored files.
- `any_spelling_read`: git named by its path, behind a backslash or behind a wrapper such as `env` or `command` is git.
- `hand_in_work_kept`: `make builder-done` first commits the whole tree as its builder left it, new files too, to
  `refs/l7r/hand-in-work/<feature>-<task>`, leaving the tree, its index and its branch as they were. A hand-in that stops says where that
  commit is; one that ends deletes it. Where the commit cannot be made the hand-in is refused with nothing done. No escape.
- `escape_with_reason`: `DISCARD_OK="<why>"` in the command lets any of the git refusals through, for work that is truly to be thrown
  away. A bare token is refused.
