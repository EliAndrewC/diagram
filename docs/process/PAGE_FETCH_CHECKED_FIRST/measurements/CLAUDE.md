- `attempts.py` in the latest run's directory, on `research/source-attempts.jsonl`: by route, the attempts since a date, how many were of a
  page with an earlier line, and how many of a page an earlier line had closed (`not-found` or `not-applicable`).
- `make guard-log GUARD=blocked-fetch FULL=1`: the fetches `blocked_fetch_refused` stopped. The refusals the scripts make write no line there.
- Its limits: the log dates a line by its day, so a window opens at a day and not at a landing; a hook's line names no question, so a page closed
  for another question counts as closed; and the log cannot show whether the reader went on because of what it was told.
