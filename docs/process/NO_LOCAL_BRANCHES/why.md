Each session and each builder already works in a tree of its own, so a branch is a second way of keeping work apart that adds
nothing.

- **`hand_branch_refused`: no kind of work is excepted.** The one use a feature had for a branch was its name, and the tools read that
  from the export or `.tooling/feature.json`.
  Every git form that makes one is read, not `checkout -b` alone: a copy, a `worktree add`, a `fetch` into a local branch, an
  `update-ref`, a push to a repository on this disk (`git push . HEAD:<name>`), and the branch git makes itself on a switch to a name
  only a remote has. A `fetch`, a `pull`, an `update-ref` and such a push also move a branch that stands, so for these git is asked
  whether it does, and only a new one is refused.
  **A few rare forms are not read**: `git send-pack`, `git fast-import`, `git subtree split -b` and `gh pr checkout`.
- **`task_branch_by_handout`: a rule of its own, for its own instruction.** A builder's work stands on `task/<feature>-<tasks>`
  from the handout to the landing, so these branches exist, and are the tool's. The handout runs git inside `karo-gate`, where no Bash hook
  sees it, so whatever the guard sees was typed by hand. It is read by the same reader as any other branch, but a `task/` name written
  by a `git update-ref`, a fetch or a local push is refused where the branch stands too.
  A hand push of one to GitHub passes by choice (`history.md` has the reason).
- **`escape_with_reason`: for a branch that is the work itself.** A bisect, or commits recovered from another session, can need a
  branch for a while; the reason in the command keeps the exception visible in the guard log. The floor of two words and eight
  characters is `GUARD_ESCAPE_STATES_REASON`'s, a ruling and not a measured value: it turns away `ok` and `yes` and lets a true
  short reason such as `CI is down` through.
- **`creation_alone`: a leftover must stay easy to clear.** A session deleting or leaving another's branch is doing what the rule
  wants. A branch on GitHub alone is no local branch: nothing is checked out on it and no commit is made there.
  A rename is judged by the name it ends in. One that ends in a `task/` name makes a `task/` branch by hand; one away from `task/`
  is a delete of that branch, and passes as a delete does (`history.md` has the commit). Why renaming one ordinary branch to
  another ordinary name passes is unexplained.
- **`mention_passes`: read command by command.** The guard judges each simple command's own words: words in a title, a message or a
  heredoc make no branch, so refusing them would stop work the rule has nothing against.
  Text a shell runs is no mention: `bash -c`, `eval`, what a heredoc, an `echo` or a `printf` gives a shell, and a script file the same
  command writes and then runs are all read as commands.
  **The reading has a limit: what the command does not hold.** A script written in one call and run in the next passes unrefused,
  and so does a program's output fed to a shell. A command inside `$(...)` is read, in double quotes too, since the shell runs it.
- **`other_repository_passes`: the rule is this project's.** A session may rightly branch in a repository it is helping with.
  The repository is the one git acts in: where the shell stands, `-C`, `--git-dir` or `GIT_DIR`. The path named elsewhere in the
  command passes nothing.
  A branch in a scratch repository, such as one a test has just made, is refused, because only `/host-l7r-repo` is excepted; no
  reason for that is recorded. `NO_BRANCH_OK="scratch repository only"` passes it.
