# `rust/phases/` - the hamlet generator

A hamlet drawn from its spec, one stage after another; `make hamlet SPEC=<spec>` runs it. Each stage's work budget is derived in
`specs/444-work-budget-program/phases/`. The stages after `waterward` are set aside in `rust/parked/`. Paths are under `src/`.

While `make switches` shows `map-work` at `off`, `make done`'s `seeds` step still builds this crate and rolls seeds through it; no other
check compiles or tests it.

The stages in the order they run, as `driver.rs` has them (`docs/process/PLACEMENT_STAGE_ORDER/`):

| # | stage | what it puts on the map |
|---|---|---|
| 1 | water frame | nothing: the bearing the land drains on and its fall, which every later stage reads |
| 2 | field | the canals and the paddy together, and the brook, which everything later keeps off |
| 3 | sink | the tail drain, a pond, or an outfall off the map |
| 4 | seat | nothing: where the settlement will stand |
| 5 | waterward | a polder's reeds outside its dike, laid before the houses because both houses and track keep off wet ground |

`docs/generated/placement-stages-frozen/hamlet-placement.html` shows one hamlet after each stage of the Python engine that is gone, with a
note on why each stands where it does: the picture the port is judged against.

| file | look here when |
|---|---|
| `driver.rs`, `driver/` | the stages' order, the spec read, the map and its record written, the finished map's checks ([`src/driver/CLAUDE.md`](src/driver/CLAUDE.md)) |
| `water_frame.rs` | the first stage: the map's plan of water, before anything is placed |
| `field.rs`, `field/` | the paddy. `build.rs` runs the comb field, `staged.rs` the polder; `rules.rs` holds what a basin is refused for; the other files are one part of a field each |
| `course.rs` | the brook's course as it is drawn |
| `sink.rs`, `sink/` | where the field's runoff ends: a pond, or a drain off the map |
| `seat.rs`, `seat/` | where the settlement sits on the field's margin, its way out and its fords |
| `hem.rs` | the dry plots laid after the seat |
| `waterward.rs` | a polder's reeds outside its dike |
| `pyrand.rs` | a knob's roll from the map's seed; a change here moves every map |
| `counts.rs` | the counters behind `make work-budget` |
| `spec_check.rs`, `bin/hamlet.rs` | one spec rolled and judged (`hamlet --check`); the command line |
