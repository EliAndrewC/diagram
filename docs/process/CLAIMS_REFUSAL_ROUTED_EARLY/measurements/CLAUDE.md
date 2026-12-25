- The lane's attempt logs (`<git common dir>/l7r-lane/attempts/*.log`), which hold what `make land` printed: `count.sh <that
  directory>` counts the logs holding each claims stop's opening words. A stop under "refused before anything ran" came before the
  landing's gate; one under "the gates are green, but the claims round" came after it, and is what the decision exists to prevent.
- `minutes.sh` reads `<git common dir>/l7r-lane/lane.jsonl` for the minutes of each attempt so stopped. An attempt's minutes hold
  what the lane does before `make land` as well, so they bound the stop's cost from above.
- A landing run outside the lane leaves no log, so the counts are the lane's alone. The logs' first day is in each run's
  figures.
- `told.sh <git common dir>/l7r-lane` lists the hand-ins told as owing a claims check, from `lane.jsonl`, and counts the hold files
  (`<batch>.claims-<k>.log`) of the batches that held a change out for one.
