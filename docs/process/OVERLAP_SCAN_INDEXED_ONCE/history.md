## An off-map shape (2026-07-26)

- **Weighed**: the box cut only when a thing is entered, against cut when the grid is asked as well.
- **Taken**: `box_clamped`.
- **Reopens**: a map with no canvas.

## Coarser checks for speed (2026-08)

- **Weighed**: fewer points and simpler shapes in the slow checks, against an index.
- **Taken**: `index_never_decides` and `check_not_coarsened`.
- **Reopens**: a check whose exact form cannot be indexed.

## The rule for every overlap check (2026-09-08, 218)

- **Weighed**: a check or a review agent to find such scans, against the rule written down.
- **Taken**: `indexed_once` and `scan_questioned`. The GM asked for it: `specs/218-efficient-overlap-checks/request.md`.
- **Rejected**: the check and the agent, by the GM.
- **Reopens**: the same scan found again in new code.
- **Measurements**: the first count
  - `2026-12-23T18-22-17Z`: 11 files ask an index and 15 call a distance to a segment
