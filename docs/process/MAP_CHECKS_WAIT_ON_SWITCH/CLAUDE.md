While the map work is on hold, the checks of the process work neither build, test nor run the code that only draws maps

The switch is the knob `map-work`, `on` or `off`. It has stood at `off` since 2026-12-17. What a switch
turned off does to the checks is `HELD_CODE_LEFT_UNCHECKED`'s; this card says what it is thrown for here.

- `map_crates_left_out`: at `off`, every run of the Rust checks (format, lint, dead code, tests, coverage) leaves out `rust/building_maps` and
  `rust/phases`, named in `CRATE=` or not: a builder's, promotion's and validation's.
- `map_paths_skipped`: at `off`, the steps of the process that run those crates' programs are skipped: the building programs' page check
  in `make quick` and in the launcher's suite, the work-budget review of a landing or a push, and the maps of `make render-sync`.
- `shared_crates_kept`: a crate the process tools build on or run is never left out, though the maps use it too: `rust/browser`,
  `rust/embed`, and the gate's `pool`, `registry`, `research` and `core`.

On again: `make tiers SET=map-work=on REASON="<why>"`, which restores every check. A map drawn by hand (`make map`, `make hamlet`) asks no
switch. Nothing is refused, so there is no escape.
