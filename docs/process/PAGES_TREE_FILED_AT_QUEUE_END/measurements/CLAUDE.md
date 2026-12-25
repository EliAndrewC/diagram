- `bash docs/process/PAGES_TREE_FILED_AT_QUEUE_END/measurements/queue-ends.sh <since> <until>` reads the first `filed` line of every
  page-session run log and counts, by the UTC day the log was last written, how each queue's own filing went.
- The bounds: a log with no `filed` line is left out, whether its queue is older than the rule, still runs or failed. A filing stopped by
  a conflict is a true refusal, so it says that somebody had to settle it, not that a rule failed. How long the tree then waited is not
  counted.
