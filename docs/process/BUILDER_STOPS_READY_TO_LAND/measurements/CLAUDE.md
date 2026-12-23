- The guard log's entries of guard `builder-stop`, counted by event and rule by the run's `firings.sh`: the live days are
  `~/.claude/guard-log/*.json`, the older ones `~/.claude/guard-log/archive/<date>.tar.gz`. An entry whose transcript is under
  `/tmp` is a test's, counted apart. `not-ready` and `background-live` are the holds, `stop-ok` and `background-stop-ok` the
  escapes, the other rules the recorded passes; `builder_tier_only` and `review_replaced` leave none.
- `git log develop`'s landed-task subjects: the span of the last 50 landed tasks.
