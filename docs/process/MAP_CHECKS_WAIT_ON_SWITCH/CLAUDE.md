While the map work is on hold, the checks of the process work neither build, test nor run the code that only draws maps

The switch is the knob `map-work`, `on` or `off`. It has stood at `off` since 2026-12-17.

- `no_record_is_on`: where the record does not give the knob, or cannot be read, it counts as `on`.
- `map_crates_left_out`: at `off`, every run of the Rust checks (format, lint, dead code, tests, coverage) leaves out `rust/building_maps` and
  `rust/phases`, named in `CRATE=` or not: a builder's, promotion's and validation's.
- `map_paths_skipped`: at `off`, the steps of the process that run those crates' programs are skipped: the building programs' page check
  in `make quick` and in the launcher's suite, the work-budget review of a landing or a push, and the maps of `make render-sync`.
- `shared_crates_kept`: a crate the process tools build on or run is never left out, though the maps use it too: `rust/browser`,
  `rust/embed`, and the gate's `pool`, `registry`, `research` and `core`.
- `map_text_still_checked`: an edit of the map crates' text still meets the checks that only read it, house style and the citations.
- `skip_named`: each skip prints one line: what was skipped, the switch, and the command that turns it on.

On again: `make tiers SET=map-work=on REASON="<why>"`, which restores every check. A map drawn by hand (`make map`, `make hamlet`) asks no
switch. Nothing is refused, so there is no escape.
