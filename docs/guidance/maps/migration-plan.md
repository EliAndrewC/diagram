# Migrating the diagram project from hand-authored maps to scripted generation

*A standing project plan, not a spec-kit feature. Individual conversions ARE spec-kit features; this
document says which ones exist, what order they go in, what "done" means for each, and the rules a
conversion has to obey. **Update the status table in section 4 as part of finishing any conversion**
- a plan nobody updates is worse than no plan.*

**Load this file when:** you are about to convert a map type to scripted generation, you are picking
up this project cold, or you are deciding whether a diagram request should be hand-authored or
generated.

**Status: hamlet tier converted (one archetype of five). Everything above hamlet is hand-authored -
and the whole hand-authored pool is FROZEN as of 2026-08-16 (section 2): exhibits, not maintained
artifacts.**

**THE FREEZE IS VISIBLE IN THE LAYOUT (feature 161).** The pool is two trees, each `<tree>/<tier>/<map>/`
with one folder per map, so a frozen exhibit and a live scripted map never sit side by side:

| tree | holds | regenerated | renders |
|---|---|---|---|
| `pool/` | the scripted hamlets + the hand-drawn Mode A sheets | every run | derived, gitignored |
| `legacy-hand-authored-pool/` | the frozen hand-authored Mode B maps | **never** | not tracked (feature 178); the mirror's copies are the exhibit |

`pool/villages/`, `pool/towns/` and `pool/provincial-cities/` no longer exist - every map they held
was frozen. **A CONVERSION NOW MOVES A MAP BETWEEN TREES**: `git mv` its folder from
`legacy-hand-authored-pool/<tier>/<map>/` to `pool/<tier>/<map>/`, and its renders become derived
and ignored automatically - there is no ignore line to add or delete either way, because the rules
are per-tree patterns. See section 5, criterion 4.

---

## 1. What is being converted

A Mode B map has three layers, and only ONE of them is changing.

| Layer | What it is | Size | Converting? |
|---|---|---|---|
| The **engine** - the Rust stages, [`rust/phases/`](../../../rust/phases/) (the Python `settlement/` package it replaced, 338 drawing methods in 16.0k lines that spanned hamlet to capital, was deleted on 2026-11-07, feature 444) | The stages that place and draw a hamlet, run by the driver through `waterward`; the stages after it (homesteads, tracks, appurtenances) parked in [`rust/parked/`](../../../rust/parked/) | 20.3k lines across 60 files, tests included (`wc -l`, 2026-12-08) | **Ported, hamlet tier only.** The tiers above have no Rust engine yet. |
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
they are ported. The Python gate held ONE floor, 100% over the whole tree (feature 174) - but the engine code the Rust port replaces, `docs/settings/coverage-exempt.json` (feature 448, the GM 2026-11-02: "We can relax that for the engine code at this pooint since that's going away, so long as we maintain it for our other Python code not currently slated to be removed (tools, automated checks for hand-drawn maps, etc).").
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
the features filed for them (the frozen hamlets and villages, the towns, the cities - `make speckit-todo` lists them),
each headed "feature 280"; read the one for the tier before drawing its first scripted map.

**What a tier's generator must carry as PLACEMENT RULES, because no review judges it any more** (feature 294, GM
2026-10-01: caste geography, agreement with a building's plan sheet and label placement *"should be struck from the subagent
review since every single one of those is something that the placement rules should handle once we have automated the
generation of maps where they are relevant"*). The town and city generators owe, each as a rule its placer guarantees and a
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

## 5. The unit of work: one conversion = one spec-kit feature

Tiers and archetypes are the right size for `/speckit-specify` -> plan -> tasks -> implement. This
document is deliberately NOT a spec-kit feature: it outlives all of them.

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
   reliable reviewer of their own output (Constitution Principle I).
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
  motivated it. When you add a check, prove it FIRES on the broken artifact before you fix it.
- **A defect in a scripted map becomes a unit test of the placer that made it** (feature 166), red on
  the defect before the fix. Coverage proves a check ran, not that it has teeth.
- **Enumerate what binds a feature BEFORE moving it.** One reservoir got moved five times because
  its three constraints (outside the crop, uphill, anchored on the main channel's last point) were
  discovered one gate failure at a time.
- **A green gate is not a good map.** A connector re-shape once deleted a well and a farmhouse and
  the gate passed it. Diff the manifest's feature counts against the previous run.

## 7. Iteration cost - measured, dated, and tracked

The GM's standing constraint: *the difference between 5 minutes and 50 minutes to implement a change
is huge, and inefficient loops have been the single biggest stumbling block.*

**The numbers live in the record, not here**: [`docs/records/timings.md`](../../records/timings.md) holds the dated blocks measured
before its producer was retired (feature 193), and the run record answers the live cost (`make audit`,
`l7r-gate measure gatecost <target>`). They are deliberately NOT duplicated into this plan, because a number written in two
places eventually disagrees with itself.

**Every benchmark records its BREAKDOWN, not just its total** (GM, 2026-08-15). A total says a loop
is slow; only the parts say what to do about it. This is Amdahl's law as a working rule: a phase
worth optimizing is one that dominates its parent, and a phase at 5% cannot be worth optimizing no
matter how badly it is written. The breakdown is coarse on purpose - phases, not functions.
Function-level profiling is the right tool once a phase is the identified target, and the wrong tool
for a standing record that has to stay cheap enough to re-run.

Three rules follow, and they bind:

- **If a change can only be tested by a multi-minute run, the loop is wrong and fixing the loop comes
  first.** Reach for the smallest artifact that can show the defect - one seed, one fall, one stage -
  and widen only once it is fixed. The gate is proof, not a probe.
- **Re-measure** after performance work, after adding a tier or archetype, and whenever a loop
  starts to feel slow. Feeling slow is how the last drift went unnoticed for a week.
- **These costs only grow as the pool grows.** Every conversion adds maps to sweep and checks to
  run, so the budget has to be watched on the way up rather than rediscovered at the top.

Wall-clock is dominated by model turn latency, not tool execution (78% in the last profile), so the
count of sequential turns is the real cost. Batch independent work into one turn; background the
final gate and act on its notification instead of waiting on it.

## 8. Order of work

Ordered by value per unit of effort, not by tier.

1. **Finish `polder_grid`** - one blocker (title vs windbreak belt), then a green cohort, then
   promote into the roll.
2. **Land-use overlays** - cheapest remaining item; the engine work is done, the generator needs to
   choose and declare. Unlocks Honda and Shimizu, and is a prerequisite for Kuwabata.
3. **`mulberry_dike_fishpond`** - completes Kuwabata, the hamlet the GM named as the next distinct
   type.
4. **`contour_terraces` and `ribbon_valley`** - closes the hamlet tier entirely, at which point
   every hamlet in the pool has a scripted equivalent.
5. **Village tier** - the first new generator. Biggest single step in the project: it must learn the
   institutions (headman, shrine, tax-free plots) and multi-field composition, and the village's funerary
   grounds - its cremation ground and its own burial ground (the GM's ruling of 2026-09-27; the owed list is
   `specs/350-village-funerary-grounds-headman-gate/`), and the shrine's
   wood in the form of the country-shrine program's knob 8, `grove form` - behind, behind and sides, sides or
   all around, by the hall's ground, rolled among the forms that fit, its edge never ruled (feature 279; the owed entry
   "the village generator draws no shrine grove, sacred tree or basin"). The scripted village MUST gate the
   headman's house: the nagayamon was the headman's right, and the GM confirmed it on 2026-09-28 ("when we begin
   scripting our village generation ... we should absolutely make sure that the village headsman's house is gated";
   research/questions/0030-the-headmans-house-and-the-rich-farmers-homestead-shoya-gono.html and 520; `specs/269-research-backfill/rulings-2026-09-28.md`). The hand-drawn village maps
   are not changed for it. The rest of what 269 left owed here (the headman's kura or a village gogura, the house's
   size, the cluster's spacing, the dosojin at the entrance) is in the same feature (350). The architectural
   question this step used to be expected to surface - whether the hamlet generator (then the Python `hamletgen/`) generalizes or whether
   tiers share a stage library - is **ANSWERED**, see below.
6. **Town, then provincial city.**
7. **Capital** - last, scripted like every other tier (the GM, 2026-10-07: Shiro Daika's hand pass is
   dropped; `legacy-hand-authored-pool/capitals/shiro-daika` stays as an exhibit, in the legacy pool since 2026-10-08). Its design inputs are `specs/344-fabric-first-generation-research-direction/`,
   "Fabric-first generation".

### The architecture question, ANSWERED (GM 2026-08-17, feature 119)

**Written for the Python engine, deleted on 2026-11-07 (feature 444):** `hamletgen`, `sitegen`,
`frame.py`, `net_acres` and the import test named below are in git history. The ruling stands for the
Rust engine: the hamlet stages are one crate, `rust/phases/`, and no shared tier-agnostic crate exists
yet - the village generator's first stage that needs a hamlet one moves it into one.

**Tiers share a library.** `hamletgen/` does not generalize into the village generator; both stand
on a shared package of tier-agnostic machinery, `l7r.diagram.sitegen`.

The Python engine lived under `l7r/diagram/`, a PEP 420 namespace portion sharing the `l7r` parent
package with the toolkit webapp; that directory now holds the interactive page, the building types and
the tools, and the engine is Rust.

**The rule that keeps `sitegen` honest, and it is the rule the village tier will actually meet:**

- **Membership**: a module belongs in `sitegen` only if its LOGIC is tier-independent -
  **parameterized by scale rather than assuming one**. A hard-coded household count, hamlet band,
  headman, ward or wall means it belongs to that tier's generator. Asking "does it say hamlet?" is
  a first filter, not the test: `net_acres` mentions both a village grain and a hamlet grain and
  takes `ftpx` as a parameter so it is right at either - the mention is the record of someone
  checking it against two tiers. `frame.py` says "hamlet" nowhere and is excluded anyway, because
  all three of its members take a `SitePlan`.
- **Direction**: `hamletgen` (and `villagegen`, `towngen` after it) imports `sitegen`. `sitegen`
  never imports them. A test asserts this rather than trusting the convention.
- **Growth: MOVE, never copy.** When the village generator needs a stage that currently lives in
  `hamletgen`, move it into `sitegen` and have both tiers import it. Copying is how two tiers
  quietly drift apart, and the drift is invisible until the maps disagree.

**`sitegen` started deliberately small** (~110 lines: the geometry helper set, the `Pt`/`Poly`/
`SQ_FT_PER_ACRE` types and units, `default_jobs`). Feature 119's research had estimated ~450 by
filename, then read the dependency edges and found the rest was hamlet-specific after all -
`frame.py` is three `stage_*(s, plan: SitePlan)` functions, and `Report` prints a hamlet cohort row.
That is the correct size for a FIRST extraction: the remaining candidates (`WIND_VECTORS`,
`FALL_BEARINGS` and friends are the obvious ones) move when the village tier makes them a second
real consumer, so the seam is observed rather than predicted.

## 9. Vocabulary

- **Mode A / Mode B** - a compound plan (one building complex) vs a settlement map.
- **Tier** - hamlet / village / town / provincial city / capital.
- **Field archetype** - how the land is farmed; **overlay** - a permanent secondary use recolored
  onto some plots.
- **Fitted cohort** - the seed range developed against. **Held-out cohort** - a seed range only ever
  measured, never tuned on. Borrowed from statistics for the same reason.
- **The roll** - the set of archetypes the generator will choose from when the spec does not name
  one. An archetype that generates but is not in the roll is opt-in only.
- **`meta.generated_by`** - the manifest tag marking a map as scripted. Checks gated on it apply new
  rules to generated maps without moving hand-authored ones. (Largely historical since the freeze:
  new rules no longer need gating, because legacy maps are never re-gated.)
- **Frozen** - a legacy map's permanent state since 2026-08-16: its artifacts kept as
  exhibits, gen never re-run, gate never re-applied. The Rust pool walk (`rust/gate/crates/pool/src/walk.rs`) holds the classification.
- **`make done`** - the full lint/type/test/coverage run.
