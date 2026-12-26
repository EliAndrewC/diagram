# Adding a type of building
<!-- PROCESS: BUILDING_TYPE_DECLARED_ONCE.declared_once -->
<!-- PROCESS: BUILDING_TYPE_DECLARED_ONCE.no_tier_in_code -->

Load this file when: you add a type of building to the pool.

A type is one declaration and one folder, and nothing else in the engine learns its name. No test asks that, so ask it here: does the diff
name the tier anywhere but in `types.json`, its program, its folder and the claims tools' list of documents? One reviewer covers every type:
what is particular to one goes in its program, never in a new agent. In order:

1. **The research pass first** (`docs/guidance/research/research-doctrine.md`): what the real thing was, its parts and their measured sizes, who lived there - recorded on the research page with footnotes, then `source-reader`, `quote-check`, `record-format` and `source-applicability` before any number reaches the declaration.
2. **Declare the type**: one object in `map-data/buildings/types.json` - `tier` (the pool folder name), `title`, `program` (the heading of its program), `hand_drawn`, `generated_exceptions` (maps in the tier whose gen writes the svg), `required` (each item's `id`, `label` regex, `band_ft`, `class`, `why`, and `optional` or per-`forms` bands), `checks` (the per-type checks that apply), `notes`.
3. **Its program**: `map-data/buildings/programs/<tier>.md`, under the heading its `program` names, with the composition rules, knobs, anchors and staffing in prose around a `<!-- types.json:<tier> -->` block; `make building-programs` renders the table (`CHECK=1` on the gate).
4. **Per-type checks, if the type has composition rules of its own**: a function in `rust/building_maps/src/audit/checks/`, a row in `rust/building_maps/src/audit/registry.rs` with a red fixture under `tests/fixtures/` that it fires on, and the check's name in the declaration's `checks` list. A composition check reads what the sheet DECLARES (`id="precinct"`, and for a shrine `hall`, `sanctuary`, `approach`, `arch`, `well`, a `<g id="fence">`), never a guess from the nearest label.
5. **The exemplar** under `pool/<tier>/<name>/`: `<name>.svg` (tracked source, its precinct marked), `<name>.notes.md` (`**Program type**`, `**Form**` where the type has one, every knob, particulars, a Review log); `make size-table` then `size-audit`, then `building-review`, each pass a row in the review ledger (`.tooling/logs/review-ledger/`). A subject that a settlement map already draws declares the map (`**On map**:`) and is drawn to it (`SHEET_FOLLOWS_ITS_MAP`): the audit then holds the sheet to the map in both directions and skips the crop check. Every type added is also a thing a settlement map may draw (a city estate on a provincial city's map, a country estate on a village's or a town's), and its sheet then follows that map.
6. **The ignore rule**: one `!pool/<tier>/*/*.svg` line in `.gitignore` for a hand-drawn tier (else the sheet is not tracked).

The pool sweep (`rust/building_maps/src/pool_sweep.rs`) picks the type up from its declaration; `make rust-test CRATE=rust/building_maps` runs it.

Then add the program to `PROCEDURES` in `rust/gate/crates/claims/src/claims/units.rs`, so that its claims are read, and to
[`CLAUDE.md`](CLAUDE.md) here.
