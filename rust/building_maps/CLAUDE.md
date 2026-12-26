# `rust/building_maps/` - the maps of buildings and compounds

One program, `l7r-building-maps`; `make` runs its commands. A HAND SHEET is an SVG someone drew, its captions placed by this crate; a
GENERATED COMPOUND is drawn whole from a `<map>.compound.json`. Either gets an interactive page; a hamlet has none
(`rust/phases/` draws hamlets). Paths are under `src/`.

While `make switches` shows `map-work` at `off`, no check compiles or tests this crate.

| file | look here when |
|---|---|
| `compound.rs`, `compound/` | `make compound`: a compound composed from its spec. `layout.rs` seats the buildings, `parts.rs` and `fixtures.rs` what stands among them, `ground.rs` finds the open ground, `roll.rs` rolls the choices, `emit.rs` writes the sheet |
| `caption_place.rs`, `caption_place/` | where a hand sheet's caption goes, how it wraps, its leader line |
| `labels/hand_sheet/` | a hand sheet read for the caption placer |
| `parse.rs`, `parse/`, `tagged.rs`, `size_marks.rs`, `grids.rs` | a sheet read for the audit: its rectangles and labels, every element with its kind, the round and drawn marks, the empty space |
| `sheet.rs` | the SVG tree those readers share; `etree.rs` is the strict XML reading beside it |
| `sheet/hand.rs`, `sheet/page.rs` | a hand sheet's captions, picture and page made in one command; its page alone |
| `audit.rs`, `audit/` | `make pack-audit`: what a sheet is checked for. Start at `audit/registry.rs`, which lists every check and the building types that owe it |
| `sweep.rs`, `pool_sweep.rs` | the pool's sheets put through those checks, one sheet or all |
| `types.rs`, `programs.rs` | the building types of `l7r/diagram/buildings/types.json`; `make building-programs` |
| `page.rs`, `page/` | the interactive page: `render.rs` the whole, `hits.rs` what the pointer meets, `explain.rs` its pop-ups' data |
| `raster.rs`, `raster/` | the picture a page shows when zoomed out, and the map of kinds under the pointer |
| `place.rs`, `notes.rs`, `dwellings.rs` | the title's card, the facts a map's `.notes.md` gives its page, what counts as a dwelling |
| `census.rs`, `census/` | `make notes-census`: the counts in a map's notes, and typed counts held to the drawing |
| `size_table.rs`, `size_table/`, `hand_sheet.rs` | `make size-table`: everything on a plan, in feet |
| `diagnostics/` | `make picture-diff`, `make page-lit` |
| `reads.rs`, `work_counts.rs` | the files a page was made from, for the cache; the counted work, for the budgets |
