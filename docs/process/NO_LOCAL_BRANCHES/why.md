Each session and each builder already works in a tree of its own, so a branch is a second way of keeping work apart that adds
nothing.

- **`hand_branch_refused`: no kind of work is excepted.** The one use a feature had for a branch was its name, and the tools read that
  from the export or `.tooling/feature.json`.
  **The code falls short of the rule.** It reads `git checkout -b`, `-B` and `--branch`, and `git switch -c`, `-C`, `--create` and
  `--force-create`. `git branch <name>`, `git worktree add -b`, `--orphan`, `git checkout -b<name>` in one word, a
  `git fetch` into a local branch and a `git update-ref` of a new one pass unrefused. That is a fault of the code.
- **`task_branch_by_handout`: a rule of its own, for its own instruction.** A builder's work stands on `task/<feature>-<tasks>`
  from the handout to the landing, so these branches exist, and are the tool's. The handout runs git inside `l7r-gate`, where no Bash hook
  sees it, so whatever the guard sees was typed by hand. Here the other git commands that make a local branch are read too, such as
  `git branch <name>`, `git worktree add -b`, `git update-ref`, a fetch into it and a push to this repository itself (`git push .`).
  A hand push of one to GitHub passes by choice (`history.md` has the reason).
  `git send-pack`, `git fast-import` and `git subtree split -b` are not read, rare enough that no hand use of them is known.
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
  The reading has a limit: it does not ask whether a shell runs the quoted text. `bash -c "git checkout -b x"`, the same words
  given to `eval`, and a heredoc fed to `bash` all pass unrefused, for a `task/` branch too. Each still makes a branch by hand, so
  it breaks `hand_branch_refused` or `task_branch_by_handout` all the same. A command inside `$(...)` is read and refused, in
  double quotes too, since the shell runs it.
- **`other_repository_passes`: the rule is this project's.** A session may rightly branch in a repository it is helping with.
  **The code falls short in one way.** It looks for `/host-l7r-repo` anywhere in the command, so a branch made here passes
  when the same command names that path. That is a fault of the code.
  A branch in a scratch repository, such as one a test has just made, is refused, because only `/host-l7r-repo` is excepted; no
  reason for that is recorded. `NO_BRANCH_OK="scratch repository only"` passes it.
