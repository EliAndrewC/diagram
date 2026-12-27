The GM put the maps aside for some weeks to work on the process, and nearly every process change still paid to compile and test them. He
asked that this stop until the maps are taken up again, to save memory, processor and waiting. It is a measure for the short run, his to
turn back on.

- `map_crates_left_out`: the two are the only crates that serve the maps alone, and no other crate builds on either, so leaving them out
  breaks no other build. Of the moves that made `rust/building_maps` due again, 98% came from a crate it builds on and not from map work,
  measured 2026-12-16 (`history.md`'s first entry). What it saves was put at about 60
  machine-minutes a day, a GUESS from the cost of each build.
  - The cost he took: a process change that breaks the maps through a shared crate, or leaves a lint in them, is found only when the
    switch goes back on, and mended there in one pass.
- `map_paths_skipped`: each of them would else build a map program from the tree's sources.
  - The launcher's own suite asks the switch too: it had run `l7r-building-maps` twice, and built it where it was stale. Its case of the
    launcher runs on a stand-in now, switch on or off, so it needs no map program.
  - `make done` still rolls the known hamlet seeds through `rust/phases`. The list of paths to skip does not name that roll, and no
    source says whether it was left on purpose.
  - A map drawn by hand is outside the switch because no gate runs those targets.
- `shared_crates_kept`: the gate's own program builds on or runs these, so the process would stop without them.
- `map_text_still_checked`: process work goes on editing comments there, to cite its decisions, and these checks build nothing.
- `skip_named`: a green check would else be read as covering the maps.
- `no_record_is_on`: every check then runs whole; no source says why.
