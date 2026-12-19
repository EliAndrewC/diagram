- The guard log's entries of guard `review-gate`, counted by event and rule: the live days are `~/.claude/guard-log/*.json`, the
  older ones `~/.claude/guard-log/archive/<date>.tar.gz`, read whole by `tar -xzO` and `jq`. `make guard-log` lists the live ones
  alone. The rule `spec-no-verdict` is the gate's spec half, another decision's.
- Of the escapes, what each reason cites, read by hand: an arbiter's ruling, a declared change of another task's, or a filed spec.
- `git log main`'s landed-task subjects - the window of the last 50 landed tasks.
- Not yet counted: how often `dispatch_answered` fires (guard `pair`, rule `dispatch-dropped`).
