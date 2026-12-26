A run, bypass or measurement record is a file of its own; a committed log stays one file, merged with all rows kept

- `one_file_an_entry`: each record of a run, a bypass or a measurement is a new file, its name giving when it was made, what it is of
  and which tree made it.
- `month_folders`: the bypasses and the gate runs stand in a folder for each month.
- `one_store`: every tree of a checkout writes the one store in its git common directory. Nothing is committed or merged at a landing.
  The measurement files that specs cite are not in it: they stay committed.
- `never_edited`: a record is not changed or deleted afterwards.
- `committed_log_merges_by_union`: a log that is committed and that many trees append rows to (the arbiter's rulings on no one task, the
  carried claims, the noted findings) stays one shared file, and `.gitattributes` gives it git's `union` merge, which keeps both sides' rows. A
  file whose writer changes a row in place (`gm-review.jsonl`, `found.jsonl`) is not given it: its conflict stops the merge.
- The guard log keeps to a file for each entry too; its names, its place and how long it is kept are `GUARD_FIRINGS_LOGGED`'s.

Not covered: a log in the git common directory that a hook adds a line to at each event, the hook event log
(`HOOK_EVENTS_LOGGED.event_a_line`) or the check passes (`CHECK_PASS_OWES_LEDGER_ROW.return_logged`). Its form is its own decision's.

No tool refuses a shared file, so there is no escape.
