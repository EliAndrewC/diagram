# Migrating the diagram project from hand-authored maps to scripted generation - part 1 of 2

Part 1 of [migration-plan.md](../migration-plan.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T35).

## 1. What is being converted

A Mode B map has three layers, and only ONE of them is changing.

| Layer | What it is | Size | Converting? |
|---|---|---|---|
| The **engine** - the Rust stages, [`rust/phases/`](../../../../rust/phases/) (the Python `settlement/` package it replaced, 338 drawing methods in 16.0k lines that spanned hamlet to capital, was deleted on 2026-11-07, feature 444) | The stages that place and draw a hamlet, run by the driver through `waterward`; the stages after it (homesteads, tracks, appurtenances) parked in [`rust/parked/`](../../../../rust/parked/) | 20.3k lines across 60 files, tests included (`wc -l`, 2026-12-08) | **Ported, hamlet tier only.** The tiers above have no Rust engine yet. |
| The **validator** - `check_village/` | RETIRED, feature 166. It was the reason this migration was safe while maps were placed by hand; once generation is scripted, a check that fires reports a bug in the placer, and the place to fix that is the placer | - | Deleted: 18,830 lines, 142 rules re-homed |
| The **composition** - a legacy exhibit's `<name>.gen.py` (not in the tree; a scripted hamlet's is its `<name>.spec.json`) | Which features exist on THIS map, where each one sits, how they relate | ~200-900 lines **per map**, hand-written | **Yes. This is the whole migration.** |

The composition layer is what costs hours per map, is where every placement bug lives, and is what
a generator can do from a spec of a few lines. The Python `hamletgen/` (2.7k lines) replaced the per-map
composition for hamlets, and the Rust driver in `rust/phases/` took its place (feature 444; `hamletgen/`
deleted on 2026-11-07): `make hamlet` turns a spec such as `pool/hamlets/inashiro/inashiro.spec.json`

```json
{"name": "Inashiro", "seed": 4, "households": 15, "down_deg": 90, "water_sink": "pond", "settlement_form": "nucleated"}
```

into a map, today drawn through the `waterward` stage, the stages after it parked. Name, size and (when the surrounding geography is already
settled) the direction water runs are the facts only a person knows. Everything else - where the
lanes go, which side the marsh is on, how many wells and who they serve, where the shrine faces -
follows from those and is the script's job.

**What is NOT converting:** Mode A compound plans (magistracies, manors, temples, keeps). They are
single buildings drawn to a program, they have their own reviewer (`building-review`) and their own
dimensional auditor (`size-audit`), and there is no cohort to fit against. If they ever get scripted
it is a separate project with a separate rationale.

## 2. Why - the case, with numbers

| | hand-authored | scripted |
|---|---|---|
| Wall-clock to a gate-passing map | **hours** (a large map has taken most of a session) | **14.7 s**, generate and gate |
| Where a placement rule lives | in one map's `.gen.py`, invisible to every other map | in the generator, applied to every map it makes |
| How a defect is found | the GM opens the PNG and spots it | the cohort finds it on some seed you never thought about |
| How a defect is fixed | edit that map | edit the generator; every future map is fixed |
| Evidence a fix worked | that one map looks right | a cohort of seeds passes the gate's placer and seed tests |

The second and fourth rows matter more than the first. A hand-authored map that gets a rule right
teaches the next map nothing. That is the actual cost being paid, and it compounds: a rule discovered today reaches none of the
hand-authored maps.

**The accepted trade** (GM, 2026-08-13): when a newly-codified rule reveals a defect in existing
hand-authored maps, we do NOT go back and fix those maps. We fix it in the generator and the map
gets fixed when its type is converted. Retrofitting by hand is the cost this project exists to stop
paying. Record the decision in the map's `.notes.md` so nobody re-discovers it as a bug.

**Extended to a full FREEZE** (GM, 2026-08-16): the hand-authored pool is no longer regenerated OR
re-gated at all. The legacy Mode B maps keep their .json/.svg/.png as permanent
exhibits (still in `pool/index.html`), the scripted maps alone are rolled (the Python `tests/test_villages.py` sweep
until 444 deleted it on 2026-11-07, `make cohort` and `make hamlet` since), and
`make map` answers `FROZEN` for a legacy exhibit and never draws it (its Rust driver, feature 449 T221; the Python `regen.py` and
its `--frozen-ok` are gone). The one pool walk (`rust/gate/crates/pool`) is the classification every tool shares. What this buys: iteration on placement rules and checks costs
nothing on maps whose authoring process is deprecated, and - the bigger half - **engine changes no
longer need to hold the legacy pool byte-identical**, so new rules ship un-flagged and the
byte-identity criterion below is retired. The known cost, accepted out loud: the above-hamlet wings
of the `settlement/` package (towns, cities, the capital) were exercised by no live map until their tiers converted,
so they were covered by tests instead - until 2026-11-07, when feature 444 deleted the package with the rest of the
Python engine; the Rust stages in `rust/phases/` draw the hamlet tier alone, and the tiers above have no engine until
they are ported. The Python gate held ONE floor, 100% over the whole tree (feature 174) - but the engine code the Rust port replaces, `docs/settings/coverage-exempt.json` (feature 448, the GM 2026-11-02, `specs/448-engine-coverage-relax/request.md`, "The GM's words, verbatim (dictated), 2026-11-02").
<!-- PROCESS: NEW_RULE_LANDS_IN_GENERATOR.inherited_on_conversion -->
A frozen map's defects against post-freeze rules are expected, not bugs; the fix is conversion.
The frozen maps' renders (svg + png) are **write-once exhibits** (GM 2026-08-16), because nothing
can faithfully re-derive them once the engine drifts. Since feature 178 no render is tracked, so the
copies on disk in the mirror ARE the exhibit (nothing re-runs a legacy map: the Rust pool walk classifies it FROZEN, and
the pool index lists it with what its folder holds), and a hand edit to an exhibit is made to those copies and to the tracked
manifest together. A converted map's renders are derived by its live generator like every other
live map's (section 5, criterion 4).

## 3. The two axes

Progress is not a single line. A settlement map is a **tier** crossed with a **field archetype**:

- **Tiers** (population, and the institutions that come with it): hamlet -> village -> town ->
  provincial city -> capital. Each tier adds features the one below does not have. A village needs a
  headman's house, a shrine, and tax-free plots; a town adds a market and a road frontage; a city
  adds walls, wards and a garrison.
- **Field archetypes** (how the land is farmed): `valley_paddy`, `contour_terraces`, `polder_grid`,
  `ribbon_valley`, `mulberry_dike_fishpond`, each optionally carrying a **land-use overlay**
  (`mulberry_fishpond`, `lotus`, `tea_fringe`).

The engine already builds all five (`carve_comb` + `finish_comb`, `build_terraces`, `build_polder`, `build_ribbon`,
plus `apply_land_use`). The generator has to learn how to COMPOSE each one - where the water enters,
what the settlement does when the field shape changes, which way the lanes run.

Archetypes are cheaper than tiers: an archetype is one new stage in an existing generator, a tier is
a new generator (or a large conditional wing of one) plus the institutions that tier owns.

## 4. Status

**Legend:** SHIPPED = in the roll, cohort-green. FITTED = generates and passes, not promoted.
STARTED = partial. NOT STARTED = hand-authored only.

### Hamlet tier - the Rust driver `rust/phases/` (the Python `hamletgen/` deleted 2026-11-07, feature 444)

Brought up to date 2026-12-08 (484 T13, read from `rust/phases/src/driver/plan.rs` and `pool/hamlets/*/*.spec.json`): the port
carried the three archetypes the Python generator had built, and no other. Each row's Python-era figure is kept as its history;
`make cohort FIELD=<archetype>` gives today's.

| Archetype | Status | Evidence | Hand-authored exemplars |
|---|---|---|---|
| `valley_paddy` | **SHIPPED** | the driver's default field (`plan.rs`); Python era: 24/24 fitted cohort, 12/12 held out | Ikegami, Akagahara, Moritono |
| `polder_grid` | **FITTED** | one of `plan.rs`'s `POLDERS`; Python era: 29/32 (8 seeds x 4 falls), blocker the title on the windbreak belt when framing is tight | Enokida |
| `contour_terraces` | NOT STARTED | no builder: the Python engine's went with it, and the Rust driver has none | Tanada |
| `ribbon_valley` | NOT STARTED | no builder: the Python engine's went with it, and the Rust driver has none | Yatsuda |
| `mulberry_dike_fishpond` | **FITTED** (feature 150, 2026-08-27) | Kuwabata (seed 21, 16 hh, `pool/hamlets/kuwabata/kuwabata.spec.json`) generates from its declaration; the other of `POLDERS`, with the `pond_layout` mosaic/grid and `dike_crop` knobs | Kuwabata (CONVERTED - the hand-authored script is in git history before 2026-08-27) |
| overlays (`mulberry_fishpond`, `lotus`, `tea_fringe`) | STARTED | the dike-pond's wholesale case only (feature 150); the scattered `lotus` and `tea_fringe` overlays have no Rust builder | Honda, Shimizu |

Generated so far: Inashiro, Kashikawa, Mizuguchi, Sawada, Kuwabata - each in its own folder under
`pool/hamlets/`; the eight hand-authored hamlets (Akagahara, Enokida, Honda, Ikegami, Moritono,
Shimizu, Tanada, Yatsuda) are in `legacy-hand-authored-pool/hamlets/`. `meta.generated_by` still marks
a scripted map, but the tree says it first.

### Above hamlet

| Tier | Scale | Status | Hand-authored exemplars | What the tier adds |
|---|---|---|---|---|
| Village | 2 ft/px | NOT STARTED | Hoshigaoka, Ueda, Kikuta, Hikari-no-Sato | headman, shrine, tax-free plots, a second field |
| Town | 1 ft/px | NOT STARTED | Hoshizora, Hirameki, Ubame | market, road frontage, crafts row, inn |
| Provincial city | 3 ft/px | NOT STARTED | Tango, Minami, Nagahara | wall circuit, wards, garrison, temple complexes, districts |
| Capital | 3 ft/px | NOT STARTED | Shiro Daika (`legacy-hand-authored-pool/capitals/shiro-daika/`, hand pass dropped 2026-10-07) | castle, great houses, the capital's own street grammar |

**The exemplars carry forms the GM's rule of 2026-09-28 eliminates** (anything attested only in modern times; feature
280). They are not redrawn: a converted tier must NOT copy them. The forms owed, by map, are in
the features filed for them (the frozen hamlets and villages, the towns, the cities - `make open-features` lists them),
each headed "feature 280"; read the one for the tier before drawing its first scripted map.

**What a tier's generator must carry as PLACEMENT RULES, because no review judges it any more** (feature 294, GM
2026-10-01: caste geography, agreement with a building's plan sheet and label placement are struck from the subagent review, each being something the placement rules handle once that map's generation is automated, `specs/294-settlement-review-rethink/request.md`, "2026-10-01 - the scope, after the session's review of the process"). The town and city generators owe, each as a rule its placer guarantees and a
test proves:

- **outcast geography** - segregated quarters, tanning, cremation, execution on marginal ground, on the way out, not among the
  community's dead (and a nuisance on its own axis: smoke downwind, filth downstream);
- **status zoning** - who sits near the seat of authority, who fronts the commercial street, who holds the deep block cores;
- **the border rule** - a structure stays on its own side of a ward or property border (the founding Ubame review's
  "building on the neighbor's soil"; no hamlet rule holds it, because at hamlet scale a border blocks nothing);
- **the Imperial-road caption** - only an Imperial road is labeled, and an Imperial road that is drawn is labeled (a declared
  caption, feature 286).

The tier's first scripted map is a map new to the pool and owes the whole-map `settlement-review`, declared `new-tier:`,
which lists these four and whether the generator carries each.


### Mode A (compound plans) - out of scope, listed so nobody wonders

Magistracies (Ochiba, Hayakawa, Ubame, plus the generic county example) and the country shrine (Hoshigaoka) are
hand-authored by design.

## 5. The unit of work: one conversion = one feature

Tiers and archetypes are the right size for one feature: a claim, a spec, a plan and its tasks. This
document is deliberately NOT a feature: it outlives all of them.

**A conversion is done when all of these hold:**

1. The generator makes the map type from a spec whose required fields are only facts a person knows.
2. **A cohort is green** - not a sweep, a cohort. Roll N maps from consecutive seeds with varying
   size, and gate every one. The bar for promoting an archetype into the roll is a green COHORT;
   this was learned the hard way when a green sweep of hand-picked cases dropped the fitted cohort
   from 24/24 to 19/24 the moment it was promoted.
3. **A held-out cohort is green.** Fit against one seed range, then measure on a range you never
   developed against. Fitted = seeds you tuned on; held-out = seeds that only ever get measured.
   Without the second number you have memorized the first.
4. **The frozen legacy pool is untouched on disk.** RETIRED as a byte-identity requirement by the
   2026-08-16 freeze (section 2): legacy gens are never re-run, so engine changes need no flags and
   nothing verifies the deprecated compositions. What remains is the trivial half: nothing in the
   conversion may regenerate or overwrite a frozen map's artifacts (`git status` stays clean apart
   from the maps you meant to change). When the conversion of a TIER lands, its legacy exemplars
   stay frozen as exhibits. And when a legacy MAP is itself converted (superseded by a scripted
   version), **move its folder into `pool/`** (`git mv legacy-hand-authored-pool/<tier>/<map>
   pool/<tier>/<map>`): the ignore rules are per-tree patterns (feature 161), so the move alone makes
   its renders derived and ignored - there is no `.gitignore` line to add or delete.
5. **`make done` is green** - the static checks, the Rust crates at 100% coverage, the guard suites (pytest left with the Python tests, feature 449 T213).
6. **A `settlement-review` pass on at least one generated map.** The gate cannot see glyph
   legibility, feature FORM, or whether the map reads as a distinct place. The author is not a
   reliable reviewer of their own output (`docs/process/reviews/part-1.md`, "Invoking a review agent").
7. **The "why" of every new number is written down** where the rule lives (CLAUDE.md's
   record-the-why rule). A bare `>= 0.82` teaches the next session nothing.
8. **This document's section 4 is updated.**

## 6. Rules the conversion obeys - each one paid for

These are the failure modes that have actually cost this project time. They are not general advice.

- **Never replicate a check inside the code it governs.** Three attempts to auto-detect when a
  channel needed its head joined - by distance, by containment, by copying the check's own three
  clauses - each fixed the new maps and broke hand-authored ones, because the check reads geometry
  (crop bounds, per-field bboxes) that does not exist at draw time. Use an explicit flag. A flag
  cannot drift; a replica silently does.
- **Placement and the check must read the same geometry.** The recurring bug shape: the placer tests
  a center and the check tests a footprint; the placer reads the envelope and the check reads the
  drawn pixels. Both are "correct" and they disagree.
- **Derive, don't pin.** A feature defined by a relationship - a towpath on a bank, a well between
  streets, a reservoir above the fields - must be computed from that geometry at draw time. A pinned
  coordinate becomes quietly false the moment the thing it referenced moves.
- **A check that never runs looks exactly like a check that passes.** `wells_off_the_wet_toe` was
  written for a hamlet and placed inside a village-scale block; it never ran on the map that
  motivated it. When you add a check, prove it FIRES on a broken artifact, in a test run with it.
- **A defect in a scripted map becomes a unit test of the placer that made it** (feature 166), written
  with the fix and run with it. Coverage proves a check ran, not that it has teeth.
- **Enumerate what binds a feature BEFORE moving it.** One reservoir got moved five times because
  its three constraints (outside the crop, uphill, anchored on the main channel's last point) were
  discovered one gate failure at a time.
- **A green gate is not a good map.** A connector re-shape once deleted a well and a farmhouse and
  the gate passed it. Diff the manifest's feature counts against the previous run.
