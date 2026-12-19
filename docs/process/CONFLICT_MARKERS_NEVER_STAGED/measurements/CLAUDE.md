- The guard log's entries of guard `conflict-marker`, counted by event and rule: the live days are `~/.claude/guard-log/*.json`,
  the older ones `~/.claude/guard-log/archive/<date>.tar.gz`, read whole by `tar -xzO` and `jq`. `make guard-log` lists the live
  ones alone.
- Of the refusals, those whose command writes a file before its last `git add` or `git commit`, by `class.py`'s text search: a
  bound on the correct work refused, not a reading of each.
- `probe.sh`: forms of `git add` put to the guard over a scratch repository holding a conflicted file; 2 is refused, 0 passed.
- `git log main`'s landed-task subjects - the window of the last 50 landed tasks.
- `l7r-gate check conflict --list .` - the files that declare a conflict.
