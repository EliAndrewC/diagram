- `python3 -I docs/process/RED_CHARGED_TO_ITS_CAUSE/measurements/charged.py <common git dir> <since> <until>` counts by day, from the lane's log and
  the pool's, the changes put out for a red by promotion and by validation, those whose repair was later answered as having nothing to
  build, and how often a rule spared a change. It then lists each such repair with the reason given.
- The bounds: a repair with nothing to build is not always a change wrongly charged, since its work may have come back by another route; and a
  change wrongly charged whose builder found something to do is not seen. A refusal's ejections are not counted.
