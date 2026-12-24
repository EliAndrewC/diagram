- The guard log's entries of guard `finished-run`, counted by event and rule: the live days are `~/.claude/guard-log/*.json`, the
  older ones `~/.claude/guard-log/archive/<date>.tar.gz`, read whole by `tar -xzO` and `jq`. `make guard-log GUARD=finished-run`
  lists the live ones alone. `run-still-going` is the refusal; `tracked-run`, `builder-running`, `another-session`,
  `waiter-armed` and `no-verdict` are the passes.
- The refusals by the target their `detail` names first.
- `git log main`'s landed-task subjects - the window of the last 50 landed tasks.
