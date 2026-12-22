`count.sh` in each run's directory sums what the sweeps removed since the day it is given, by the reason the guard log holds and by what
started the removal (count, GB), then the percent of the cache's disk free. Run it from the repository's root; `commands.txt` has the
line as run. `make cache-clean DRY=1` prints what would go now. Whether a live build was taken is not counted: a build rebuilt
soon after its removal is looked for by hand.
