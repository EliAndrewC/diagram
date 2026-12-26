A building sheet declares its captions, and one placer seats them

- `declared`: a caption is written with its words, face, size and fill, and with what it names; it has no position and no leader.
- `placer_seats`: `rust/building_maps/src/caption_place.rs` seats every caption by the same order of places: inside what it names, else beside it, else farther off with a leader.
- `nothing_named_stops`: a caption that names nothing it can find stops the render, which prints the fix. There is no escape: the caption is given a `data-names`.

**Asked too**: `map-data/buildings/checklist.md` puts these to each new sheet. A sheet that departs says so, with its reason, in its notes.
