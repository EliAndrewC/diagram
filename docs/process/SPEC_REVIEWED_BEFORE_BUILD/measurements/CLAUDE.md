How this decision is measured:

- The guard log's entries of guard `review-gate`, counted by event and rule: the live days are `~/.claude/guard-log/*.json`, the older
  ones `~/.claude/guard-log/archive/<date>.tar.gz`, read whole by `tar -xzO` and `jq`. The rules `spec-no-verdict` and `spec-and-map`
  are this decision's refusals; the rest are the map half's.
- An escape (`review-gate-ok`) opens the whole gate, so its reason is read by hand for whether it cites a spec.
- `git log develop`'s landed-task subjects - the window of the last 50 landed tasks.
- Not counted: pushes of a feature's code that `unreviewed_refused` never asked about, which leave no entry in the log.
