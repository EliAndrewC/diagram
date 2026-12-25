# Diagrams: usage - part 2 of 2

Part 2 of [usage.md](../usage.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T35).

## Output convention

Finished diagrams live in **two trees**, each `<tree>/<tier>/<map>/` - one folder per map, holding that map's whole bundle (feature 161):

- **`pool/`** - what is LIVE: regenerated and re-gated on every run.
  - `pool/hamlets/<map>/` - **Mode B** scripted settlement maps (`villages/`, `towns/`, `provincial-cities/`, `capitals/` appear here as those tiers convert)
  - `pool/magistracies/<map>/`, `pool/country-shrines/<map>/` - **Mode A** hand-authored plans, one folder per building type. Hand-authored BY DESIGN - a compound is small enough that scripting it buys nothing
- **`legacy-hand-authored-pool/<tier>/<map>/`** - the FROZEN hand-authored Mode B exhibits (GM 2026-08-16): never regenerated, never re-gated. A map leaves this tree only by being CONVERTED to scripted generation, when its folder moves into `pool/`
- scratch output (a trial render, a `make cohort` run's output) goes to the session's scratchpad, never into the repository; the top-level `wip/` was retired on 2026-10-08

`pool/index.html` (`make pool-index`, written by the Rust pool walk) lists every map of both trees on one page, grouped by tree and tier, each linking its rendered page where it has one. Each map is a set of files sharing the map's name, inside its own folder (e.g. `pool/hamlets/inashiro/inashiro.*`):

- `<subject>.svg` - the drawing. **A hand sheet: this IS the source** (hand-authored, tracked). **A generated compound: DERIVED** from its `.compound.json`. A hamlet's drawing is `<subject>.driver.svg`, derived from its `.spec.json` by the Rust driver.
- `<subject>.png`, `<subject>.html` - the raster and the interactive page (always derived, never tracked - feature 178)
- `<subject>.notes.md` - design notes: intent, knob settings, deliberate choices, review log; the second source for the `building-review` / `settlement-review` checks. **Every pool subject carries one**: intent that lives only in gen comments means a future session cannot tell a deliberate oddity from a regression
- `<subject>.spec.json` (a hamlet) or `<subject>.compound.json` (a generated compound) - the map's spec, which `make map MAP=pool/<tier>/<subject>` draws through the generation cache (the `.gen.py` wrappers went with feature 449 T221)
- `<subject>.json` - the Mode B manifest: the record every rule, tool and interactive page reads

<!-- PROCESS: RENDERS_DERIVED_NOT_TRACKED.render_untracked -->
<!-- PROCESS: RENDERS_DERIVED_NOT_TRACKED.hand_sheet_tracked -->
What git tracks and why: [`docs/process/RENDERS_DERIVED_NOT_TRACKED/`](../../../process/RENDERS_DERIVED_NOT_TRACKED/CLAUDE.md) and the comments in `.gitignore`.

Subject names: lowercase-kebab-case, descriptive (e.g., `ochiba-magistracy`, `wasp-keep-hachinaga`, `kitsune-mori-pilgrimage-trail`).

## References

- [`pool/magistracies/ochiba-magistracy/`](../../../../pool/magistracies/ochiba-magistracy/) - canonical Mode A worked example and template (its large house a recorded deviation, not a size to copy)
- [`pool/magistracies/hayakawa-magistracy/`](../../../../pool/magistracies/hayakawa-magistracy/) - Mode A example B: the generic magistrate's-manor program instantiated fresh
- [`research/contents.json#tiers`](../../../../research/contents.json#tiers) - the Mode B tier index, beside the topic pages (water, fields, homesteads, ways, vegetation, religion-and-death, presentation, towns, cities, urban features, archetypes)
- [`building-programs.md`](../building-programs.md) - the Mode A compound programs, split out of `docs/guidance/maps/buildings.md`
- [`research/`](../../../../research/) - the research behind every rule; `make record` builds the site a reader opens
- [`rust/phases/`](../../../../rust/phases/) - the scripted hamlet generator, the Rust driver and its stages (`make hamlet`, `make map`, `make cohort`), the method the project is migrating to ([`docs/guidance/maps/migration-plan.md`](../migration-plan.md)); the stages after `waterward` are parked in [`rust/parked/`](../../../../rust/parked/). The Python engine it replaced - `hamletgen/`, `settlement/`, `overlap/` and the `tests/gate/` seed tests - was deleted on 2026-11-07 (feature 444) and lives in git history
- [`make pack-audit`](../../../../rust/mode_a/src/audit.rs) - Mode A automated audit of a compound SVG; run it before presenting a compound plan
- [`rust/phases/src/driver/check.rs`](../../../../rust/phases/src/driver/check.rs) - the finished map's checks, what no placer's unit test can replace
- Legacy Mode B exhibits, one per form (read each one's `.notes.md`; their generators are not in the tree):
  - [`villages/kikuta/`](../../../../legacy-hand-authored-pool/villages/kikuta/) - pond-fed single comb-field, LINEAR ribbon village
  - [`villages/hikari-no-sato/`](../../../../legacy-hand-authored-pool/villages/hikari-no-sato/) - the water-first SPLIT (multi-block) village
  - [`hamlets/moritono/`](../../../../legacy-hand-authored-pool/hamlets/moritono/) - a hamlet beside a forest, water flowing E->W
  - [`hamlets/akagahara/`](../../../../legacy-hand-authored-pool/hamlets/akagahara/) - a DISPERSED hamlet on red-clay ground
  - [`towns/hoshizora/`](../../../../legacy-hand-authored-pool/towns/hoshizora/) - an unwalled county-seat town on an Imperial road
  - [`towns/hirameki/`](../../../../legacy-hand-authored-pool/towns/hirameki/) - a walled town, every legal water topology
  - [`towns/ubame/`](../../../../legacy-hand-authored-pool/towns/ubame/) - an unwalled BORDER town with no Imperial road; smoke downwind, filth downstream
  - [`provincial-cities/tango/`](../../../../legacy-hand-authored-pool/provincial-cities/tango/) - a walled provincial city sized budget-first ([`research/contents.json#city-sizing`](../../../../research/contents.json#city-sizing))
  - [`provincial-cities/minami/`](../../../../legacy-hand-authored-pool/provincial-cities/minami/) - a `peaceful` wall tier and a program that does not fit an ordinary city's budget
- The GM's setting notes (gm-assistant, mounted read-only at `/host-l7r-repo/gm-assistant`; on GitHub: <https://github.com/EliAndrewC/gm-assistant/tree/main/setting>):
  - `/host-l7r-repo/gm-assistant/setting/village-headsmen.md` - village structure, strip-allocation/usufruct, headman role (Mode B grounding)
  - `/host-l7r-repo/gm-assistant/setting/median-domain.md` - sizing data (samurai per town, etc.)
  - `/host-l7r-repo/gm-assistant/setting/government.md` - role hierarchies (ministries, magistrates, etc.)
  - `/host-l7r-repo/gm-assistant/setting/hierarchies.md` - administrative structure (province / county / village)
  - `/host-l7r-repo/gm-assistant/setting/demographics.md` - populations
  - `/host-l7r-repo/gm-assistant/setting/castes.md` - caste assignments
- gm-assistant's [temple skill](https://github.com/EliAndrewC/gm-assistant/tree/main/.claude/skills/temple) - temple organization (for diagrams of religious sites)
- gm-assistant's [relic skill](https://github.com/EliAndrewC/gm-assistant/tree/main/.claude/skills/relic) - Japanese authenticity triangle; relic conventions
- [`docs/process/reviews/part-1.md`](../../../process/reviews/part-1.md), "Invoking a review agent" - the author is not the only reviewer of a drawing
- [Part 1](part-1.md), "Labeling rule" - Japanese authenticity
