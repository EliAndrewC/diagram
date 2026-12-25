- `bash docs/process/RED_CHANGE_TAKEN_OFF_STAGING/measurements/ejections.sh <since> <until>` counts, by UTC day, from the lane's log and its
  repairs: reverts made, and those that took later hand-ins; reds fixed on top, by reason; reverts not made; hand-ins ejected with
  another; changes held out of a batch, and those with followers; and `owed` lines for a snapshot that reverts what `develop` holds.
- The bounds: `develop-held-red` counts lines, several to one ejection. A held-out line is written for a hold of any kind, not a red alone.
  Whether an ejection was right is not counted.
