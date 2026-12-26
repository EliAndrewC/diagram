# Which kinds of map a script draws, and what each next one must learn

Load this file when: you take up a kind of settlement map that no generator draws yet, you pick up the conversion from drawing by hand
to drawing by script, or you finish a conversion. <!-- PROCESS: GENERATOR_PROVEN_ON_UNSEEN_SEEDS.status_brought_up -->

This is a standing plan: each conversion is a feature, and ends by bringing the tables here up to date. The hamlet is converted, with two
kinds of field of its five. Everything above the hamlet was drawn by hand and is frozen in `pool/legacy/`
(`docs/process/LEGACY_MAPS_FROZEN/`). When a conversion counts as done: `docs/process/GENERATOR_PROVEN_ON_UNSEEN_SEEDS/`. What the tiers
may share: `docs/process/TIERS_SHARE_ONE_STAGE/`.

## What a generator takes over

The arrangement of a map: which things stand on it, where, and how they relate. It costs hours a map by hand, every misplaced thing comes from
it, and a script does it from a spec of a few lines, such as `hamlets/inashiro/inashiro.spec.json`. Building and compound maps are apart: they
are drawn by hand from their program, or whole from a `.compound.json` by `rust/building_maps/src/compound/`, and none waits on this plan.

## Two directions

A settlement map is a **tier** crossed with a **kind of field**.

- **Tiers**, each with things the one below lacks: hamlet, village, town, provincial city, capital.
- **Kinds of field**, how the land is farmed: `valley_paddy`, `contour_terraces`, `polder_grid`, `ribbon_valley`,
  `mulberry_dike_fishpond`. An **overlay** is a lasting second use on some plots: `mulberry_fishpond`, `lotus`, `tea_fringe`.

A kind of field is the cheaper: one new stage in a generator that stands. A tier is a new generator, with the institutions it owns.

**The roll** is the set of kinds the generator chooses from when a spec names none. **SHIPPED**: in the roll, its runs of seeds green.
**FITTED**: it draws and passes, and is not in the roll. **STARTED**: in part. **NOT STARTED**: drawn by hand alone.

## The hamlet

Read on 2026-12-08 from `rust/phases/src/driver/plan.rs` and the specs; `make cohort FIELD=<kind>` gives today's figure. The driver draws as
far as its `waterward` stage; the later stages are in `rust/parked/`. A parked stage is resumed only once the session has talked with the GM
(`rust/parked/CLAUDE.md`).

| kind of field | state | what shows it | drawn by hand |
|---|---|---|---|
| `valley_paddy` | **SHIPPED** | the driver's default; the Python engine passed 24 of 24 fitted seeds and 12 of 12 held out | Ikegami, Akagahara, Moritono |
| `polder_grid` | **FITTED** | the Python engine passed 29 of 32: the title fell on the windbreak where the frame was tight | Enokida |
| `contour_terraces` | NOT STARTED | no builder in Rust | Tanada |
| `ribbon_valley` | NOT STARTED | no builder in Rust | Yatsuda |
| `mulberry_dike_fishpond` | **FITTED** (feature 150) | Kuwabata draws from its spec, with the `pond_layout` and `dike_crop` knobs | none left |
| overlays | STARTED | the dike-pond's own alone; `lotus` and `tea_fringe` have no builder in Rust | Honda, Shimizu |

Generated: Inashiro, Kashikawa, Mizuguchi, Sawada, Kuwabata.

## Above the hamlet

| tier | scale | state | drawn by hand | what the tier adds |
|---|---|---|---|---|
| Village | 2 ft/px | NOT STARTED | Hoshigaoka, Ueda, Kikuta, Hikari-no-Sato | headman, shrine, tax-free plots, a second field |
| Town | 1 ft/px | NOT STARTED | Hoshizora, Hirameki, Ubame | market, road frontage, crafts row, inn |
| Provincial city | 3 ft/px | NOT STARTED | Tango, Minami, Nagahara | wall circuit, wards, garrison, temples, districts |
| Capital | 3 ft/px | NOT STARTED | Shiro Daika, its hand pass dropped on 2026-10-07 | castle, great houses, its own street grammar |

**Do not copy a form from an old map unread.** They hold forms known only from modern times, which the GM ruled out on 2026-09-28 (feature
280). What each tier owes for them is in its feature (`make open-features`), and `F357` lists it by map.

- **Village** (`F380`): its cremation ground and its own burial ground (the GM's ruling of 2026-09-27); the shrine's wood in one of the forms
  of the shrine program's `grove form` knob, rolled among those that fit the hall's ground, its edge never ruled; the headman's house with
  its gate, a nagayamon (`F269/rulings-2026-09-28.md`).
- **Town and city** (`F381`, `F382`): the four rules of `docs/process/TIER_OWES_PLACEMENT_RULES/`.
- **Provincial city** (`F382`), asked before its layout: does an Imperial road run through it; is there a river, a fed moat or a canal, or is
  it dry; and how strongly is its wall defended? The spacing of towers for a border seat, a garrisoned one and a peaceful one is on
  `research/questions/0148-towers-along-the-city-wall-mamian.html`. Its notice board is a marker 11 px long, in the frame's own proportions,
  where the true frame would be smaller; the record keeps the true size.
- **Capital** (`F382`): scripted like the rest, and last. Its design inputs are in `F344`, "Fabric-first generation".

## The order

By what each is worth for its effort, once the GM has agreed to resume: `polder_grid` into the roll; the overlays; the terraces and the
ribbon valley, which close the hamlet; the village, the largest single step; the town; the provincial city; the capital.

A converted map's folder moves with `git mv pool/legacy/<tier>/<map> pool/<tier>/<map>`, and no ignore line changes.
<!-- PROCESS: LEGACY_MAPS_FROZEN.folder_moves -->
A frozen map that breaks a later rule is expected, not a bug: the fix is its conversion.
<!-- PROCESS: NEW_RULE_LANDS_IN_GENERATOR.inherited_on_conversion -->
