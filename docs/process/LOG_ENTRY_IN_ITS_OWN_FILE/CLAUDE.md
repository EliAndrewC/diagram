A run, a bypass or a measurement is recorded as a file of its own, never as a line of a shared file

- `one_file_an_entry`: each record of a run, a bypass or a measurement is a new file, its name giving when it was made, what it is of
  and which tree made it.
- `month_folders`: the files stand in a folder for each month.
- `one_store`: every tree of a checkout writes the one store in its git common directory. Nothing is committed or merged at a landing.
- `never_edited`: a record is not changed or deleted afterwards.

Not covered: a log in the git common directory that a hook adds a line to at each event, the hook event log
(`HOOK_EVENTS_LOGGED.event_a_line`) or the check passes (`CHECK_PASS_OWES_LEDGER_ROW.return_logged`). Its form is its own decision's.

No tool refuses a shared file, so there is no escape.
