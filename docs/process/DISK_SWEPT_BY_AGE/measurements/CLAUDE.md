`count.sh` in each run's directory sums what the sweeps removed since the day it is given, by the reason the guard log holds and by what
started the removal (count, GB), then the percent of the cache's disk free. Run it from the repository's root; `commands.txt` has the
line as run. `make cache-clean DRY=1` prints what would go now. Whether a live build was taken is not counted: a build rebuilt
soon after its removal is looked for by hand.

- `2026-11-27/t278-variants/` - whether keeping fewer variants of a crate, or an earlier idle cutoff, costs a later build time.
- `2026-11-27/t515-prune/` - what pruning inside a live build directory would free.
- `2026-12-19/dead-builds/` - how much of the build cache was builds no tree could use.
- `2026-12-22/501-t89-dead-units/` - the builds that a crate's added dependency leaves behind, and what taking them freed.
