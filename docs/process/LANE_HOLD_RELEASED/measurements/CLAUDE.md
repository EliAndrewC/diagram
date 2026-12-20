- The lane's log (`<git common dir>/l7r-lane/lane.jsonl`): its `hold` and `release` lines paired by `holds.sh`, each hold's minutes, and the `owed`
  lines whose `why` is `hold`, which say what waited under it at 30 minutes.
- `make guard-log GUARD=pool-idle SINCE=<the last run>`: the reminders, rule `lane-held-remind`. The log's files reach back about a day, so run
  it within a day of a release, or read no figure of reminders from it.
- `git log origin/develop`'s landed-task subjects: the window of the last 50 landed tasks.
