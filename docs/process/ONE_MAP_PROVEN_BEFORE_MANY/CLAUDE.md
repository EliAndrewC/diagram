A change to the engine is proven on one map first, and is not done until its whole tier has run

- `one_map_first`: a change is tried on the one map that shows it before a sweep of any kind.
- `tier_before_done`: a rule tuned on one map is a guess until a cohort, a run of many seeds, has passed it.
- `baseline_first`: the same seeds are run on the unchanged engine first, and both counts go in the commit message or the
  feature's notes.
- `pool_before_kept`: a speed change that moves maps is kept only once the whole pool passes.

**Asked, not refused**, so there is no escape:

- `each_value_shown`: question 8 of `docs/process/map-work-checklist.md` asks, of a knob, that each of its values be shown to do
  the job.

Kept by hand, cited nowhere: `pool_before_kept`, by whoever makes the speed change.
