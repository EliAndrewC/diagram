# Migrating the diagram project from hand-authored maps to scripted generation - part 2 of 2

Part 2 of [migration-plan.md](../migration-plan.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T35).

## 7. Iteration cost - measured, dated, and tracked

The GM's standing constraint: *the difference between 5 minutes and 50 minutes to implement a change
is huge, and inefficient loops have been the single biggest stumbling block.*

**The numbers live in the record, not here**: [`docs/records/timings.md`](../../../records/timings.md) holds the dated blocks measured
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
