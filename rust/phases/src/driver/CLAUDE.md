# `driver/` - a pool hamlet rolled through its stages

`make hamlet SPEC=pool/hamlets/<name>/<name>.spec.json` runs `src/bin/hamlet.rs`, which calls `driver::roll` and writes
`<name>.driver.svg` and `<name>.driver.json` beside the spec. What each stage is handed is
`specs/444-work-budget-program/t42-brief.md`. `make work-budget` runs `hamlet --budget`, built with the counters, and sets each
stage's operations against `docs/settings/work-budget.json`.

| file | look here when |
|---|---|
| `../driver.rs` | the comb's stages in order; a stage's refusal handed back as an error, with no map |
| `polder.rs`, `polder/mottle.rs` | a polder: its block, seat and waterside reeds, and their drawing; the patches of earth on a dike or a pond's bank |
| `plan.rs` | what is settled before the first stage: the canvas, the fall, the water frame's knobs, a dike-pond's forms |
| `spec.rs` | a spec's fields and how they are read |
| `svg.rs` | the map's SVG: the layers, the palette, and the count of marks by kind |
| `toe.rs` | what the seat is handed: the wet toe below the field, and a ring grown by the lane's width |
| `record.rs` | the JSON record |
| `check.rs` | the finished map's checks; `make cohort` fails a seed that breaks one |
| `seeds.rs` | `make seeds`: the seeds known to fail rolled again, and fresh ones beside them |
