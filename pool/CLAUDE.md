# `pool/` - the live maps, `pool/<tier>/<map>/`

- A hamlet (`hamlets/`) is drawn by the engine from its `<map>.spec.json`; a compound with a `.compound.json` (`magistracies/`) from
  that. The other sheets of `magistracies/` and `country-shrines/` are drawn by hand: the `.svg` is the source.
- `<map>.notes.md` says why the map is as it is. Every render but a hand-drawn `.svg` is untracked; `make map MAP=pool/<tier>/<map>`
  draws it.
- A hamlet's tracked `<map>.json` is an old record, of the drawing as it last stood in early November 2026; `make map` does not write it. What the
  map holds now is in `<map>.driver.json`, untracked, which `make map` writes. `rust/gate/crates/review_owed/src/reviews/owed.rs`
  reads the old one as what the base drew, where `main`'s copy of the new one is missing or counts nothing.
- Each map is a folder whose files share its name, lowercase words joined by hyphens that describe the place. Every map has a
  `<map>.notes.md`, which its reviewer reads: without it a choice made on purpose looks like a fault. <!-- PROCESS: RENDERS_DERIVED_NOT_TRACKED.render_untracked -->
  <!-- PROCESS: RENDERS_DERIVED_NOT_TRACKED.hand_sheet_tracked -->
- `make map` writes a map's drawing, picture and page, so `resvg` is never called by hand for one. To look at a building sheet, `make sheet-render
  SHEET=<svg> OUT=<png>`: at 2400 px wide or more the smallest labels can be read. A trial render goes to the scratchpad.
- `index.html` (`make pool-index`) lists every map of both trees, live and frozen.
- Which kinds of map have a generator, and what each next one must learn: `CONVERSION.md`.
- No session adds or removes a map unasked: which maps the pool holds is the GM's decision.
- A frozen map's renders cannot be rebuilt: its generator is not run, and the engine has changed since. The 39 in
  `/diagram/pool/legacy/` (19 `.svg`, 19 `.png`, 1 `.html`) are untracked and are the only copies this container can reach, so never
  delete or overwrite one there. In any other tree a missing one is no bug and nothing to draw again. Their checksums:
  `F503/steps/legacy-sums.txt`.
- The frozen maps: `docs/process/LEGACY_MAPS_FROZEN/`. Adding or removing a map: `docs/process/POOL_MAPS_CHOSEN_BY_GM/`. How maps are
  drawn and cached: `rust/gate/crates/pool/cache.md`.

<!-- the engine's dev loop applies to a map's spec too -->
@../l7r/diagram/CLAUDE.md
