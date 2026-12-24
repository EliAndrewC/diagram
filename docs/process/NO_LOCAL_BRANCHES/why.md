Each session and each builder already works in a tree of its own, so a branch is a second way of keeping work apart that adds
nothing. It also cost: a session committed on a branch, and the sync script of the day pushed the local ref named `main`, not
the commit the tree stood at. The push was rejected as out of date while every diagnostic said the work was strictly ahead.

- **`hand_branch_refused`: no kind of work is excepted.** The one use a feature had for a branch was its name, and the tools read that
  from the export or `.tooling/feature.json`.
  **The code falls short of the rule.** It reads `git checkout -b`, `-B` and `--branch`, and `git switch -c`, `-C`, `--create` and
  `--force-create`. `git branch <name>`, `git worktree add -b`, `--orphan`, `git checkout -b<name>` in one word, a
  `git fetch` into a local branch and a `git update-ref` of a new one pass unrefused. That is a fault of the code.
- **`task_branch_by_handout`: a rule of its own, for its own instruction.** A builder's work stands on `task/<feature>-<tasks>`
  from the handout to the landing, so these branches exist, and are the tool's. The handout runs git inside `l7r-gate`, where no Bash hook
  sees it, so whatever the guard sees was typed by hand. Here `git branch <name>` and `git worktree add -b` are read too. A hand
  push, or an `update-ref`, that makes one passes: the task that built the rule named neither, and no source gives a further reason.
- **`escape_with_reason`: for a branch that is the work itself.** A bisect, or commits recovered from another session, can need a
  branch for a while; the reason in the command keeps the exception visible in the guard log.
- **`creation_alone`: a leftover must stay easy to clear.** A session deleting or leaving another's branch is doing what the rule
  wants. A branch on GitHub alone is no local branch: nothing is checked out on it and no commit is made there.
- **`mention_passes`: read command by command.** The guard judges each simple command's own words. Read as one text, a command that
  only filed a task about branches was refused.
- **`other_repository_passes`: the rule is this project's.** A session may rightly branch in a repository it is helping with.
  **The code draws this wrongly both ways.** It looks for `/host-l7r-repo` anywhere in the command, so a branch made here passes
  when the same command names that path; and it refuses a branch in a throwaway repository a test has just made, which is not this
  project's either. Both are faults of the code. Until they are mended, `NO_BRANCH_OK="scratch repository only"` passes the second.
