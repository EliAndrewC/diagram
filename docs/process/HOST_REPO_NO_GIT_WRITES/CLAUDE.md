The GM's repository takes no git write from a session

- `git_write_refused`: a Bash command that makes a git write against `/host-l7r-repo` (a commit, a push, an add, a checkout and the
  like) is refused before it runs. The GM does their own git there: leave the commit to them.
- `read_only_passes`: git that only reads there, such as `git -C /host-l7r-repo log`, `diff`, `show` or `status`, runs.
- `edits_pass`: editing a file there is no git write, and this decision does not refuse it.
- `misread_escape`: `HOST_GIT_OK` with a reason lets a command through, as `HOST_GIT_OK="<why>" <command>` or
  `<command>  # HOST_GIT_OK: <why>`. It is for a command that only reads and was taken for a write, never for a write. With no
  reason, the command is refused.
- `git_read_alike`: which words count as git, and when a command is only mentioned, are as `docs/process/HISTORY_NEVER_REWRITTEN/`
  says (`git_however_spelled`, `mention_passes`).
