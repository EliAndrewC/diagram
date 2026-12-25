- `sh floor-refusals.sh <YYYY-MM-DD>`, run in the container from the repository's root, counts the lane's gate logs that hold the floor's
  refusal, by batch, those that say `No space left on device`, the times `DISK_OK` was taken since that day, and the space free now.
- The bounds: the lane's logs alone are read, so a refusal of a gate run by hand is not counted. The guard log begins on 2026-11-25, so an
  earlier escape is not seen.
