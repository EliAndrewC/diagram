A new task's id is given in one place, past every id any tree or branch can already hold, so no two tasks share one

It covers the ids `make task-add` gives, a feature's `T<n>` and a standalone task's `S<n>`, and those of the filings the tools make
themselves. A feature's own number is `make claim`'s.

- `one_filing_at_a_time`: a filing holds its feature's lock, or the one lock of all the standalone tasks, shared by every tree of the
  repository, from before the id is chosen until the filing is kept or withdrawn. One that waits 120 s (a GUESS) for it is refused with
  nothing written, the lock's file named. Instead: wait for the other filing to end, or stop it where it hangs (`fuser -v <the lock's
  file>` names its process), and file again.
- `id_past_every_branch`: the id is one past the highest that stands in the tree, on `main`, `origin/main`, `staging` or `develop` as
  last fetched, or in the reservations. Open, finished and withdrawn tasks, the plan's sections and the ids `specs/task-map.tsv` says were
  moved out all count; an id that a title only quotes does not.
- `reserved_before_written`: the id is recorded in `task-ids.txt`, in the git directory the trees share, before the task is written. A
  reservation that cannot be written refuses the filing. Instead: make that file writable and file again.
- `unfiled_id_given_back`: a filing its checks refuse gives its reservation back. A task that was filed keeps its id for good, withdrawn
  or not.
- `standing_id_refused`: a task about to be written as a file of its own is refused where its id already stands in the tree, on
  `develop` or on `staging`. Instead: file again.

No rule has an escape. `KARO_TASK_ADD_LOCK_WAIT` sets the seconds of the wait: longer where the filings ahead are known to be still at work.
