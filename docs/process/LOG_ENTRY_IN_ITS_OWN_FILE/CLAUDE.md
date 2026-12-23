A log that several sessions add to is a directory with a file for each entry, never one shared file

- `one_file_an_entry`: each record of a run, a bypass or a measurement is a new file, its name giving when it was made, what it is of
  and which tree made it.
- `month_folders`: the files stand in a folder for each month.
- `one_store`: every tree of a checkout writes the one store in its git common directory. Nothing is committed or merged at a landing.
- `never_edited`: a record is not changed or deleted afterwards.

No tool refuses a shared file, so there is no escape.
