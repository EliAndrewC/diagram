Work is isolated by its tree, not a branch: a local branch made by hand is refused

**Refused** by `rust/guard/tree_rules/src/guards/no_branch_hooks.rs`, in a Bash command:

- `hand_branch_refused`: a git command that makes a local branch, for a feature's work or any other. Instead: commit on the detached
  HEAD of your own tree and hand in, `make builder-done` (a builder) or `make file-staged` (the coordinator); a feature is named
  by `export SPECIFY_FEATURE=<NNN-slug>`, never by a branch.
- `task_branch_by_handout`: a git command that makes a `task/` branch, a builder's. Instead: `make builder-tree T=<task>`, the
  one command that makes them; for a tree of your own, ask the session for a handout.

**Escape**, for both:

- `escape_with_reason`: `NO_BRANCH_OK="<reason>"` in the command, for a branch truly needed: a throwaway bisect, recovering another
  session's work, a handout's branch repaired by hand. A bare one is refused, by `GUARD_ESCAPE_STATES_REASON`'s floor.

**Passes**, needing no escape:

- `creation_alone`: switching to a branch, listing, renaming a `task/` branch away and deleting; a push to a branch on GitHub alone.
- `mention_passes`: a branch-making command only quoted, in a task title, a commit message or a heredoc.
- `other_repository_passes`: a command on another repository, `/host-l7r-repo`.

Owners: the backup branches on GitHub `UNLANDED_WORK_BACKED_UP`; what may be written in `/host-l7r-repo` `HOST_REPO_NO_GIT_WRITES`.
The same guard's refusals of a hand move of `staging` or `develop` and of a push to main belong to no decision yet.
