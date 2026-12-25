Uncommitted work is not lost: a git command that would discard it is refused, and a hand-in commits it first

- `discard_refused`: a `git checkout` or `git restore` of a path, or a forced `git checkout -f <branch>`, that would discard
  uncommitted changes in a tracked file is refused, the files named. Commit the work first; or, where the command was only a note,
  write it without the checkout.
- `lossless_passes`: a command that would lose nothing passes: a clean or an untracked file, changes all staged and checked out from
  the index, a branch switch not forced, a `--staged` restore that leaves the working file alone, a command only mentioned.
- `merge_side_passes`: while a merge is in progress, `--ours` and `--theirs` pass on a file in conflict. On any other changed file,
  and outside a merge, they are refused.
- `tree_removal_refused`: `git worktree remove` of a worktree holding modified, staged or untracked files is refused, with the command
  that commits them.
- `any_spelling_read`: git named by its path, behind a backslash or behind a wrapper such as `env` or `command` is git.
- `hand_in_work_kept`: `make builder-done` first commits the whole tree, new files too, to `refs/l7r/hand-in-work/<feature>-<task>`.
  Where it cannot, it is refused with nothing done. No escape.
- `escape_with_reason`: `DISCARD_OK="<why>"` in the command lets any of the git refusals through. A bare token is refused.
