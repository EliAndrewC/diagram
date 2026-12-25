The GM's repository takes no git write from a session

- `git_write_refused`: a Bash command whose git lands in `/host-l7r-repo` and changes that repository, or one beside it there, is
  refused before it runs: any git command but one known only to read, a push to it from elsewhere too. The GM does their own git there:
  leave the commit to them.
- `gm_assistant_copy_passes`: a separate copy of gm-assistant, under its `.worktrees/` or its older trees' directory, takes the git writes that stay in
  the copy, and may be made, moved or removed. In one made by `git worktree add`, a write to the branches, tags or settings it
  shares with the main tree is refused.
- `read_only_passes`: git that only reads there, such as `git -C /host-l7r-repo log`, `diff`, `show` or `status`, runs.
- `edits_pass`: editing a file there is no git write, and this decision does not refuse it.
- `misread_escape`: `HOST_GIT_OK` with a reason lets a refused command through, as `HOST_GIT_OK="<why>" <command>` or
  `<command>  # HOST_GIT_OK: <why>`. Its known case is a command that only reads and was taken for a write.
  With no reason, the command is refused.
- `git_read_alike`: which words count as git, and when a command is only mentioned, are as `docs/process/HISTORY_NEVER_REWRITTEN/`
  says (`git_however_spelled`, `mention_passes`).
