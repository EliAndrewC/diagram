Who may write where: a builder or document agent in its own tree, a spec agent in its feature, others by narrower idents

**Refused** by `rust/guard/builders/src/guards/builder_confine_hooks.rs`, naming the same path in the builder's tree and the `cd` its
reset shell needs:

<!-- PROCESS: GUARD_FIRINGS_LOGGED.refusals_budgeted -->
- `builder_confined`: a pool builder's Edit, Write, `NotebookEdit` or shell write outside the tree the pool's registry holds for
  its task, any path opening `/tmp/claude-`, its own tasks' scratch `/tmp/<feature>-t<n>-*`, the large
  (a build, a repository copy, 1 GB or more) by the same name in the external drive's `/ext/builds/scratch/` while its marker is there, or the common git directory's `karo-tmp-kept/builders/` (a copy's build folder, `~/.cache/l7r-cargo-target/<that name>`, too), `/tmp/karo-check`, `/dev`, a fresh
  `mktemp` place in no git tree and the common git directory's `karo-handoffs/` and `karo-reports/`. Its refusals and those of the next rule have a budget of their
  own, not the 10 a day of `GUARD_FIRINGS_LOGGED.refusals_budgeted`: at most 0.1 a builder at work (a GUESS).
  `scripts/gates/karo-gate.sh` refuses a make in a copy, or with a target folder, under such a `/tmp` name, naming the large place;
- `git_writes_placed`: a builder's git write judged where git runs, and a write after a `cd` the command does not stop on
  failure judged where the shell stood too: in a tree, or anywhere for a removal, unless the directory stands, so that the `cd` cannot fail.

**Refused** by `rust/guard/tree_rules/src/guards/spec_commit_hooks.rs`, naming the commit limited to the agent's own paths and the unstage:

- `spec_commits_own_feature`: a `spec-amend` or `spec-cycle` `git commit` carrying a path outside its own `specs/open/features/<feature>-*/`;
- `ledger_by_tool`: such a commit of the review ledger, naming to `spec-cycle` `make ledger-owed ... COMMIT=`;
- `agent_edits_not_swept`: the main session's `git add` or `git commit` whose paths take a file that a `spec-cycle`, `spec-amend`,
  `tier-cycle`, `close-out-runner` or `verdict-apply` has edited and nobody has committed. Instead: the session's own paths, named.

**Given a tree of its own**, by `make paperwork-tree FOR=<dispatch>`:

- `paperwork_own_tree`: an agent that only writes documents (a `spec-cycle` and its `spec-amend`, a `verdict-apply`, a close-out)
  commits in a tree made off `staging`'s tip for that one dispatch, and files from it by `make file-staged`. Once it has reported,
  `make paperwork-tree-drop` removes the tree, refused while it holds work `staging` lacks: file that first, or
  `REASON="<why>"`, a reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks, drops it anyway; with less the refusal stands.

**Escapes**, a reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks (less is refused), recorded
(`make guard-log GUARD=builder-confine` or `GUARD=spec-commit`):
`BUILDER_CONFINE_OK="<reason>"` in the command, or the brief's line `BUILDER_CONFINE_OK: <reason>` for the Edit and Write
tools and the job's shell writes, for `builder_confined` and `git_writes_placed`; `SPEC_COMMIT_OK="<reason>"` for
`spec_commits_own_feature` and `ledger_by_tool`; `SWEEP_OK="<reason>"` for `agent_edits_not_swept`.

**Held by the narrower idents:**

- `make_only`: every run through its make target is `EVERYTHING_RUNS_THROUGH_MAKE`'s;
- `pool_trees`: a tree made or removed only by the pool's commands is `BUILDER_TREES_FROM_POOL`'s;
- `coordinator`: the coordinator's refused writes, carries, log reads and scratchpad Reads are
  `COORDINATOR_ONLY_ORCHESTRATES`'s.
