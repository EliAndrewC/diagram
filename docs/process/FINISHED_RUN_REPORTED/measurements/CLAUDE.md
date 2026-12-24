- The guard log's entries of guard `finished-run`: the live days are `~/.claude/guard-log/*.json`, the older ones
  `~/.claude/guard-log/archive/<date>.tar.gz`, read whole by `tar -xzO` and `jq`. `finished-not-running` is this decision's report.
- The reports by day, and by the target and the result their `detail` names.
- The reports within 2 s before a `run-still-going` refusal of the same session: a turn's end that lost its report.
- The runs of the shared run log since the last report, which no session was told of.
