# Placement: draw order, footprints, and the keep-clear contract - part 2 of 3

Part 2 of [placement.md](../placement.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Centers, footprints, and aggregates: which one a rule is allowed to use

<!-- PROCESS: CLEARANCE_JUDGED_BY_FOOTPRINT.center_where_right -->

The GM, 2026-07-27, after the boundary-stone defect, `specs/503-top-level-tidy/rulings-2026-07-27.md`, "Centers, footprints, and aggregates: which one a rule is allowed to use (2026-07-27)". An audit of all 42 center-distance sites
and 29 `point_in_poly`-on-a-center sites says: a blanket ban would break three things that are
right, and would still have missed the defect that prompted it. **Four families. Say which one your
rule is in, in a comment, at the point of the test.**

| family | measure | why | examples |
|---|---|---|---|
| **Gap VERDICT** - "N ft of clearance", "these must not overlap" | `edge_gap` / `within_edge_gap` / `sat_overlap` on real rotated corners. **Never** a center, **never** a circumscribed radius | the answer is a distance you could pace out between two walls | `execution_ground_outside_the_settlement`, `town_has_cremation_ground`, `burakumin_quarter_segregated`, `execution_ground_clear_of_the_dead`, `wells_among_dwellings`, `farm_sheds_attached` |
| **CLASSIFICATION / counting** - "which ward", "how many inside the wall", "what share of this quarter is civic" | center, deliberately | a building belongs to ONE ward; footprint-testing double-counts a building on a seam and the ward populations stop summing to the town | the 29 `point_in_poly(b["x"], b["y"], wall)` sites |
| **ASSOCIATION / reach** - "is there a well within reach", "do monk houses cluster at their temple", "is this yard on the water" | center, deliberately | the tolerance (75-480 px) dwarfs the footprints and the question is neighborhood membership, not clearance; converting them re-tunes ~21 calibrated constants to fix nothing | `settlement_dwellings_watered`, `city_monk_houses_by_their_temple`, `_ty_on_water` |
| **PREFILTER** in front of an exact test | circumscribed radius, deliberately | over-stating an extent can only ADMIT a pair the exact test then rejects - the index prunes, it never decides. Tightening these would start rejecting before the exact test runs | `fire_tower_standoff`, `no_structure_overlaps`, `city_house_doors_unblocked`, `within_edge_gap`'s own prefilter |
| **POINT FIXTURE** - a distance to a gate, torii, sluice gate or bridge | point, unavoidably | these are recorded as bare `[x, y]` in the manifest and have no footprint to test. If one ever gains `w`/`h`, the rules that measure to it become gap verdicts and move to row 1. **The kido left this row on 2026-07-27**: it never had `w`/`h` either, but it records `parts` - each drawn rect's rotated corner quad - and `guard`, so it always had a real footprint that nothing read. The trigger condition is therefore not "gains `w`/`h`" but "records ANY drawn extent"; check the record, not the two field names | `city_inspection_station_at_each_gate`, `city_kosatsuba_per_gate`, `city_temple_approach_has_torii`, `wall_towers_evenly_spaced` |

**The three conventions that were live before this, and what each cost.** Raw center-to-center
understates clearance by the sum of both half-extents, so a rule promising 120 ft delivered ~60;
`0.5 * math.hypot(w, h)` is the half-DIAGONAL, over by up to 41% on a square and more on a long
rect; `max(w, h) / 2` is the same error differently sized. The approximations' error **flips sign**
with the rule - subtracting too much makes a "must be far" rule strict and a "must be near" rule
lenient - so they are not even a uniform safety margin.

**The ratchet, not the doc.** `test_gap_verdicts_read_footprints_not_centers` plants two features at
exactly the offset where the conventions disagree and pins which verdict is right. Verified to have
teeth: of its nine entries, reverting the helper to raw centers breaks six and reverting it to
circumscribed radii breaks the other three - every entry is caught by one revert or the other. **Add
an entry when you add a gap rule** - a rule that lives only in this table has already been proven
not to hold.

**THE SWEEP IS DONE; DO NOT REDO IT, EXTEND IT.** Two passes, because the first one's METHOD had the
same shape of blind spot as the bug it was hunting. Pass 1 grepped `math.hypot(...["x"]...["x"]...)`
and found 42 sites across 34 checks. That regex cannot see a record compared against an unpacked
`(x, y)` tuple, which hid a second tranche of 45 sites across 36 checks - and one of them,
`tanning_yard_clear_of_dwellings`, was a live 120 ft gap verdict reading 150 ft where the yard's own
corner stood 76 ft from a farmhouse wall (Tango). Everything else in the second tranche classified
as point-fixture, association/reach, classification, or one SIDE test
(`dwellings_above_field_drain`, whose "is the house clearly on the wet side" question is a bearing,
and deliberately center-based). If you add a distance rule, put it in the right row of the table
above and give it a ratchet entry - that is cheaper than a third sweep.

**One measurement, not several.** `edge_gap` is now the only exact footprint-gap helper.
`_fr_gap`/`_fr_poly` - feature 016's own, written before it and doing the same job by the same
method - was folded in on 2026-07-27. Two CORRECT helpers for one question is how the three wrong
conventions got started; if you find yourself writing a third, use `edge_gap`.

**And a fourth axis, which no footprint discipline reaches: AGGREGATE PROXIES.** The boundary-stone
defect was not a footprint bug. `dist(stone, centroid) < dist(ground, centroid)` would stay green
with perfect geometry on both sides, because the centroid - an average of every dwelling - was
standing in for the built EDGE, and a settlement is not a disc. **Never let an aggregate stand in
for the distributed thing a verdict is about.** Measure to the nearest member (or, where the
settlement has a rampart, to the wall - the edge it actually has). `execution_ground_on_the_outcast_
side` still dots against the centroid and that is correct: a BEARING is an aggregate question. A
DISTANCE is not.

**Known debt, recorded as debt rather than design:** `_fits` center-testing `block_polys` (item 1 above).

## Adding a new map feature: the KEEP-CLEAR CONTRACT (read this before writing the glyph)

**And its FEATURE CLASS (feature 150).** Every `add*()` at the glyph's emit site carries the class
the interactive page highlights it under - `cls="<key>"` or `with self.feature("<key>"):` - and
the key is a row of `l7r/diagram/interactive/classes/` with its explanation and label; ink the
GM has ruled NOT highlighted is tagged `"-"` with a row in `NOT_HIGHLIGHTED_RULINGS`. The gate
check `all_ink_is_ruled_on` fails a scripted hamlet on ink with no class and on a key the
registry does not know, so a new glyph without its class shows up at the next reference roll.
Index: [`../l7r/diagram/interactive/CLAUDE.md`](../../../../l7r/diagram/interactive/CLAUDE.md).

<!-- PROCESS: NEW_KIND_NAMES_ITS_KEEPOUTS.keepouts_named -->
<!-- PROCESS: NEW_KIND_NAMES_ITS_KEEPOUTS.overlap_forbidden_unless -->
The GM's observation, 2026-07-25, after a new building shipped sitting on a ring road, `specs/503-top-level-tidy/rulings-2026-07-25.md`, "Each new kind of thing names what it must not overlap (2026-07-25)". That is now a solved problem, and this is the whole of what you have
to do.

**One registry, and everything follows from it.** A new footprint feature goes in
`_OVERLAP_STRUCTS` (`l7r/diagram/overlap/taxonomy.py`) - or, if it is MEANT to overlap something, in
`_OVERLAP_EXEMPT` with the reason. You cannot forget: `every_feature_classified_for_overlap` fires
when a generator emits a feature key nobody classified. Membership alone then governs the feature
against EVERYTHING on the map, because the registry gives it an overlap CLASS (`SOLID`, `GROUND`,
`WATER`, `WAY`, `ANNEX`, `COVER` - `OVERLAP_CLASS` in the same module) and the class matrix, forbidden
by default with every permission carrying its reason (`_MATRIX_PERMISSIVE` and its siblings), decides
every pair; `matrix_violations()` in `l7r/diagram/overlap/matrix.py` is the one place that judgment is
made. There is no per-hazard check list to keep in step any more: the fifteen-hazard battery and the
`solid_structs(M)` footprint builder it read went with the check battery in feature 166.

**Don't hand-list keys in a keep-clear rule.** A check or probe that reads its own list of manifest keys falls
behind the registry, and a check that never sees your feature looks exactly like a check that passes; the matrix
closes that class, because a pair the registry does not permit fails whichever feature is newer.

**The ratchet.** Since feature 287 M8 the matrix is refused at RECORD time, not audited after: every footprint the
settlement records goes through the registry of what stands (`overlap/registry.py`, a grid index filed as each record
lands), a hamlet raises `OverlapRefused` on a record the matrix forbids on what stands, and every placer asks
`Settlement.admits(key, record)` before it chooses (the finished-map test `test_no_feature_overlaps.py` is retired,
research R8). `tests/settlement/test_homestead_parts.py` censuses the roster. A new feature with no class fails the
classification guard before it ever reaches the matrix. **A permission or a prohibition in the class matrix extends
the contract to every existing feature at once** - that is the cheap way to answer the next "should not overlap with X".

<!-- PROCESS: NEW_KIND_NAMES_ITS_KEEPOUTS.captions_too -->
**The same contract covers CAPTIONS** (GM 2026-07-26). A feature protected from every solid
neighbor is still not protected from a label dropped on top of it, and a hand-written list of caption-protected
keys fell behind twice in two days. `_LABEL_GROUP` now maps each manifest key to the caption GROUP a
label must name to be allowed over it, `_LABEL_EXEMPT` excuses the few that do not need protecting
(with the reason), and `every_solid_feature_classified_for_labels` fired when a key was in neither (both checks went
with `check_village/`, feature 166; the registry now lives in `overlap/taxonomy.py` and the one caption placer reads it).
The permission side is derived from the same registry - a group's name IS its caption word
("brewery", "martial hall", "execution ground") - so a classified feature can caption itself with
no second list to remember. The named branches in `_label_allows` survive only for SYNONYMS: a
caption reads "Temple of Benten" or "Governor's Mansion", not "temple" or "governor".

<!-- PROCESS: CLEARANCE_JUDGED_BY_FOOTPRINT.outline_recorded -->
**RECORD A FOOTPRINT THE EXTRACTOR CAN READ - classification is only half.** GM, 2026-07-27, `specs/503-top-level-tidy/rulings-2026-07-27.md`, "RECORD A FOOTPRINT THE EXTRACTOR CAN READ - classification is only half (2026-07-27)" `matrix_extents` reads `x`+`w`/`vw`,
a `poly`/`outline` ring, a stroked polyline, or a `parts` list of rotated quads. A record matching
NONE of those is extracted as nothing, and a feature the extractor never reaches is invisible to
every matrix check in both directions no matter how carefully it is classified and mounted - which
looks exactly like a feature with nothing wrong (three keys were in that state until an audit went looking). The
audit is cheap and worth re-running whenever a new key appears - per manifest, compare each classified key's
record count against `collections.Counter(k for k, *_ in matrix_extents(M))`; any key with records
and no extents is blind. And where one glyph draws SEVERAL rects, record them as `parts` (rotated
corner quads) rather than a bounding box, and split out any part that does not share the whole
feature's permissions - a gateway may stand on the fence it pierces, its watch box may not.

**The same disease turns up in PLACEMENT PROBES, where it is quieter**: a caption probe with its own hand-written key
list reported a clear box beside a feature it had never heard of. A probe iterates **any manifest list of dicts
carrying w/h**, so nothing has to be remembered into it. Two sibling lessons, both worth generalizing:

- **A probe must measure the box the CHECK will measure.** That probe sized its trial box with
  `_text_width` (the PIL glyph measurement) while `labels_clear_of_other_buildings` (since retired) read the box
  `_record_label` writes (`len(text) * size * 0.55`), which is ~2px wider per side at caption size. The
  probe cleared, the gate did not. Same rule as "placement and its check read the SAME manifest
  source", one level down: geometry, not just data.
- **A probe that gives up silently is worse than no probe.** When none of its nine candidate rings
  was clear it left `label_xy` as None and the caption fell back to the default seat - on top of three
  dwellings. It searches sixteen rings now, but the shape of the bug is the fallback, not the number.

**And a caption that is DEFERRED cannot be reserved by reading it back.** `place_caption` seats at
`finish()`, so `s.M["labels"][-1]` right after the call returns some *earlier* label, and a gen that
reserves that box reserves the wrong ground. Worse, the ladder
seats a deferred caption against a map that is already full, so it takes the LEAST-BAD spot rather
than a clear one. A deferred caption's ground has to be reserved by hand, BEFORE the packs run.

**So the checklist for a new feature is:** write the glyph with its feature class; record it under a new manifest key
with a footprint the extractor can read; add that key to `_OVERLAP_STRUCTS` (or `_OVERLAP_EXEMPT` with the reason) and
give it a caption group in `_LABEL_GROUP`; run the suite. A keep-clear rule no class pair covers is a matrix entry,
never a bespoke check with its own key list.

**The placement side.** `open_seat` verifies the whole FOOTPRINT against **the bound**, because a bound is a hard
edge (the ring-road loop, the wall) and a footprint crossing it is drawn on the patrol road at any overhang;
`block_polys` and corridors stay center-tested even there, deliberately (item 1 above). `footprint=False` gets the
center-only answer a pack would take (`test_open_seat_refuses_a_seat_whose_FOOTPRINT_crosses_the_bound` holds this).

## Two placer bugs of the same shape: INDEX vs POP

`pack` and `frontage` POP each item they seat; `rowpack` walks an INDEX and leaves the list intact.
So the `_shortfall` call added to `rowpack` on 2026-08-11 - copied from its siblings - handed over
the WHOLE list as "what did not fit", and every run reported an ask of exactly double what the gen
gave it. The symptom is nastier than a wrong number: a run seating half its ask reads as seating a
quarter, and trimming the ask to the reported figure halves it again, so the correction has a fixed
point at 50% and never converges. Four rounds of automated trimming chased that before anyone read
the loop. **When you add bookkeeping to a placer, check whether it consumes its work-list or indexes
it** - and if a correction loop is not converging, suspect the measurement before the geometry.

## RANDOMNESS IS POSITIONAL OR SCOPED - never "wherever the stream happens to be"

**THE REQUIREMENT IS RETIRED; THE PRACTICE STAYS (feature 219, GM 2026-09-08).** This section was written as a rule
the gate proved - an upstream change in the number of random draws must not move a map - with the measurement below
as its reason and the immune test as its proof. The GM retired the requirement, `specs/219-no-roll-of-our-own/request.md`, "Feature 219 - the GM's request, verbatim (2026-09-08)". The test, `rollcache.extra_draws` and
`_perturbed_manifest` went with it, and nothing proves the property any more. What follows is how the engine's
randomness IS structured, and why it was built that way - every current draw site uses the two mechanisms, and a new
draw is easier to reason about if it does too - not a rule a gate enforces.

The practice: **a feature's randomness depends on the feature, not on how much randomness the map has drawn
before it.** Two mechanisms, and one of them fits every case.

- **A per-feature attribute** - a house's rake, its wall color, whether it has a kura, which kind a
  ring seat gets - comes from **`self._hjit(x, y, salt)`**, which is a deterministic hash of the
  position. Its docstring has said why since it was written: "so it never ripples other placement or
  household counts". Pick an unused salt (1.0, 2.0, 3.0, 7.0, 11.0, 13.0, 21.0, 22.0 and 0.7/1.3/2.1
  are taken; `_quad` owns 71.0+).
- **A phase or a region** - a pack's seat jitter, a pasture's outline, a grove's crowns, a well grid,
  a ring's candidate seats - runs inside **`with self.rng_scope(name, *key)`**, whose stream is a hash
  of (map seed, name, key) and which restores the outer stream on the way out. Key it on the thing
  that identifies the instance: the bbox, the street run, the base polygon. Repeat calls on one key
  get their own numbers via a per-key counter, so two packs over the same ground do not twin.

**Why it was built that way (GM 2026-08-08):** when everything drew from one global stream, any change in the NUMBER
of draws before a phase re-rolled that phase however unrelated it was - a caption resize in a city's temple quarter
dropped a farm shed on a garden 700 px away, and debugging a map you did not change is the expensive kind of work.

**Converting a draw site re-rolls the whole pool once**, so batch them: convert everything you
intend to, THEN regenerate and fix the fallout in one pass. Fixing fallout between conversions is
work you will throw away, because the next conversion produces a different fallout set.
