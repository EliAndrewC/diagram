- What promotion and validation ran and went red on, by kind of check, from the lane's log, and how long a hand-in took, from the event
  log: `stages.sh <from> <to>` in a run's directory.
- The bounds: a red says where a fault was found, not whether it had broken `develop` for anyone, which no log records. An attempt may hold
  several reds, and a batch several attempts. A coverage run runs the crate's tests, so a failing test may stand under either. A hand-in's
  time is its whole span, its waits among it, and one not finished may have been refused or stopped on a conflict.
