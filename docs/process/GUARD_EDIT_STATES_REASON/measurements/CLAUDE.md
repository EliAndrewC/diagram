- The guard log (`make guard-log GUARD=guard-file SINCE=<YYYY-MM-DD>`), one row a firing: `count.sh <since> <until, left out>` counts
  the rows by event and rule. `no-marker` is a refusal for want of a reason, `guard-permit` and `guard-edit-ok` an edit let
  through on a permit or a marker, `read-reminder` a Read told.
- A refusal counts as warned where a Read of the same path was told in the 24 hours before, and as followed where an edit of the
  same path went through on a reason within the hour, a run of refusals of one path counting once. The path carries its tree, so
  the same file in two trees is two paths.
- The tasks are those the subjects of `develop`'s commits name in the window. A refusal's task is not logged, so refusals over tasks
  is a bound from above. A write from a shell is the make-only guard's row, not counted here.
