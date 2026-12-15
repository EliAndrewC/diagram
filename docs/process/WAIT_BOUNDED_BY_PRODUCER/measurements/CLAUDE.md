- `make guard-log GUARD=no-poll SINCE=<date>` - the no-poll guard's firings by event and case: `proof-of-life`,
  `backgrounded-file-wait`, `wait-ceiling` and `escaped-ceiling` rewrites, `self-match-launch` refusals.
- `make guard-log GUARD=finished-run SINCE=<date>` - the finished-run guard's firings; `waiter-on-a-dead-producer` its reports.
