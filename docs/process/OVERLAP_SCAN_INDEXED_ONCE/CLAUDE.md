What a placer asks of every candidate is indexed once, and the index never gives the answer

- `indexed_once`: ground that does not change during a search is indexed once and asked for each candidate, never read through
  again for each. That holds for the edges of one long outline too.
- `index_never_decides`: the index says what is near; the exact shapes decide.
- `check_not_coarsened`: a check is made faster with the same verdict on every input it judges. A placer may be changed to draw
  another map.
- `box_clamped`: a box handed to a grid is cut to the canvas, both when a thing is entered and when the grid is asked.

**Asked, not refused**, so there is no escape:

- `scan_questioned`: question 6 of `docs/process/map-work-checklist.md` asks it of each new rule of placement.
