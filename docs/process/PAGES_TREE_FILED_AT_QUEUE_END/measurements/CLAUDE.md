- `bash docs/process/PAGES_TREE_FILED_AT_QUEUE_END/measurements/queue-ends.sh <since> <until>` reads the first `filed` line of every
  page-session run log and counts, by the UTC day the log was last written, how each queue's own filing went.
- The bounds: a log with no `filed` line is left out, whether its queue is older than the rule, still runs or failed. A filing stopped by
  a conflict is a true refusal, so it says that somebody had to settle it, not that a rule failed. How long the tree then waited is not
  counted.
- `bash docs/process/PAGES_TREE_FILED_AT_QUEUE_END/measurements/queue-stops.sh <since> <until>` lists each end that stopped on a conflict:
  the kinds of file its filing named, whether its tree had taken `staging` or `develop` in, and the kinds git's merge of the whole tree
  with `staging` leaves in conflict.
- Its bounds: a filing names the files of the first commit it stops on, so later stops are unseen. `staging`'s tip is the one its reflog
  gives for the time the log was last written, so a log whose time falls outside the reflog, or whose commit is gone, cannot be read.
