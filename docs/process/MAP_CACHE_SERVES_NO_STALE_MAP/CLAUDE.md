A map is served from the cache only while everything it was drawn from stands unchanged

- `inputs_held`: a live map is drawn again when its spec, a file its engine reported reading, its engine's binary or the picture
  switch changed; for a building sheet, the font set too.
- `miss_is_read`: a file the engine looked for and did not find counts as read, so making it later draws the map again.
- `late_change_unpublished`: a map one of whose files changed after its engine started is put in its folder and not in the cache,
  so the next run draws it again.
- `published_whole`: an entry counts only once its files, the table of reads and its own record are all written, in that order. A
  table that is gone or unreadable throws every entry away.
- `one_run_at_once`: a run holds the cache's lock to its end, and a second waits.

**Asked, not refused**, so there is no escape:

- `new_read_reported`: question 15 of `docs/process/map-work-checklist.md`: is a file the engine newly reads reported through
  `reads::note` (`rust/building_maps/src/reads.rs`)?
