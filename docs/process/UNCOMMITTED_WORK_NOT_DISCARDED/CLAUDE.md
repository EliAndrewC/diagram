A git command that would throw uncommitted work away is refused until the session says it means it

- `discard_refused`: a `git checkout` or `git restore` that would overwrite a tracked file holding uncommitted changes is refused, the
  files named: `git checkout -- <path>`, `git checkout <path>`, `git restore <path>`, or `.` for the whole tree. Git is asked about
  each path, in the tree the command names. Commit the work first; or, where the command was only a note, write it without the checkout.
- `lossless_passes`: a clean file, an untracked file, a branch switch or creation, a `--staged` restore that leaves the working file
  alone, and a command only mentioned all pass.
- `merge_side_passes`: while a merge is in progress, `--ours` and `--theirs` pass, on one path or on `.`. A plain checkout of a changed
  file is still refused then, and so are the two flags outside a merge.
- `tree_removal_refused`: `git worktree remove`, forced or not, of a worktree holding modified, staged or untracked files is refused,
  with the command that commits them. A clean tree passes, and so does one holding only ignored files.
- `any_spelling_read`: git named by its path, behind a backslash or behind a wrapper such as `env` or `command` is git.
- `escape_with_reason`: `DISCARD_OK="<why>"` in the command lets any of these refusals through, for work that is truly to be thrown
  away. A bare token is refused.
