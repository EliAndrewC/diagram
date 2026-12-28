- `sh second-thing.sh [<n>]`, run from the repository's root, prints the last `<n>` (10) closed standalone tasks that answered question 1 of the
  Measurement list, question 7 of the Speed-up list or question 5 of the Token-efficiency list, newest first, with those answers. Whether one names
  a thing that must not get worse is read by a person and written in the run's `read.tsv`.
- `sh second-thing.sh bytes` prints what the reminders cost: the bytes of the lines that name the rule in each list, which a task of that type
  carries into its own file.
- The bounds: a feature's tasks are not read, nor is a ranking, which answers no list.
