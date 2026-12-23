# Placement: draw order, footprints, and the keep-clear contract - part 1 of 3

Part 1 of [placement.md](../placement.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## DRAW ORDER: read this BEFORE changing where anything is placed or drawn

Most of what a Mode B feature gets wrong is not geometry, it is ORDER. A drawing method sees only
what is in `self.M` at the moment it runs, and a placement method avoids only what is in the
registries at the moment it runs - so "tree not drawn on a roof" and "building not placed under a
canopy" are the SAME rule enforced from two different points in the sequence. This map cost four
fail-read-fix cycles to reconstruct; it is written down so nobody pays for it twice.

**The three registries, and who honors them:**

| registry | holds | consulted by |
|---|---|---|
| `block_polys` | no-build polygons (field envelopes, the wood, dry plots, the manor court) | `_rect_blocked` tests a whole FOOTPRINT (homestead bundles); `_fits` -> `_in_blocked` tests only the candidate's CENTER (urban packs) |
| `placed` | `(x,y,w,h)` of everything already standing | `_fits` keeps each candidate a half-diagonal + 4px clear |
| `grove_rects` | tree footprints, deliberately kept OUT of `placed` so adjacent groves may abut | `_fits` (same clearance rule), `_east_trees` (garden morning-sun) |

**That `_fits` asymmetry is the trap.** A block poly stops a farmstead whose footprint merely touches
it, but stops an urban building only when its CENTER lands inside - so a wide building can put half
its roof over blocked ground. If a feature must keep whole footprints out, `placed`/`grove_rects`
(distance-based) is the registry that does it; `block_polys` alone is not enough.

**SEE IT BEFORE YOU READ IT.** `docs/generated/placement-stages-frozen/hamlet-placement.html` is Inashiro rolled one
stage at a time, with a plate of the map after each of its stages (eighteen at feature 176) and a note on why that
stage sits where it does. It is FROZEN (feature 444 amendment 11): generated on 2026-10-31 from the Python engine, since
deleted, and kept as the Rust port's reference, so `make placement-stages` now only says so; its per-stage prose was keyed by
function name, never hand-edited.
The page is the picture; this document is the rulebook.

**THE ORDER IS `STAGES` IN `hamletgen/driver.py`, and it is the authority.** If you move a stage, move its row here
in the same change - a table that disagrees with the tuple it names is the failure this section exists to prevent.
A stage's NAME is not evidence of what it draws (stage 1 draws nothing, and a blank first plate was once reported as a
bug): `placement_stages.py` decides plate or no-ink card from a record-count delta around the call.

| # | stage | what it puts on the map |
|---|---|---|
| 1 | `stage_water_frame` | **nothing - it draws no ink at all.** Settles the drainage bearing and the land's fall and writes twelve values to `meta`; every later stage reads them |
| 2 | `stage_field` | the water skeleton AND the paddy - the comb builder returns canals and plots from one call, so intake, head race and field ditches arrive here, not in stage 1. Since feature 230 the BROOK is drawn here too and runs on past the fan down one flank (`brook_skirt`), and the intake's weir - when the roll gave one - is drawn over it (`draw_intake`); everything placed later must keep off that course, which the corridor `s.stream` registers is what does it |
| 3 | `stage_sink` | tail drain, pond or off-map outfall |
| 4 | `stage_seat` | **nothing.** Decides WHERE the settlement sits (`plan.seat`), which `stage_homesteads` depends on. One half of what used to be `stage_ways`; the other half is stage 7 |
| 5 | `stage_waterward` | a polder's WATERWARD reed fringe (feature 150): the strips outside the dike on the flanks that face the water, derived from the seat - laid BEFORE the houses and the track because it reserves wet ground both must avoid (laid in the hinterland it was drawn over an already-routed connector). No ink on a valley hamlet |
| 6 | `stage_homesteads` | the farmhouses, seated with no lane anywhere on the map (feature 128, the GM's rule: water and fields, then FARMHOUSES, then every lane without exception) |
| 7 | `stage_track` | the CONNECTOR, derived from the houses that landed (the field spur it also laid went in feature 417 T50; the field is reached by the web). Before the appurtenances, so a well is sunk where the track already runs |
| 8 | `stage_appurtenances` | yards, gardens, byres, wells, sheds |
| 9 | `stage_pond_stock` | a dike-pond hamlet's pig sties, on the banks of the ponds nearest the houses (feature 150 A3; the duck pen retired, 269 B32) |
| 10 | `stage_burial` | the hamlet's own burial ground, on its knob (feature 273: a ground at its edge, or none, its dead in the village's): seated against the placed houses and wells, before the web because it reserves ground the web and the scrub work around |
| 11 | `stage_web` | the lane web - last of the BUILT things, because it fills leftover ground where everything above reserves it |
| 12 | `stage_lane_wells` | the communal wells the lanes wait for: a clustered hamlet's lane-side wells on a lane's verge, then any well the rolled form could not seat, the old ladder marked `fallback` (feature 374 wave 154, 0196) |
| 13 | `stage_pond_bank` | a tail pond's bank, rolled bare or planted sparsely with mulberry and cudrania: the trees seated round the bank beyond the reeds where each stands off every roof, wellhead, sun ground, tread, crop and water (feature 385 T08, 0061) |
| 14 | `stage_hinterland` | marsh, the coppice scan, the farmstead FIXTURES (privy, heap, bath, coop, stack, hokora, persimmon - seated after the web so no lane is re-threaded, before the bamboo and the scrub, which keep off them; feature 133 T53-T59), the household bamboo, then the SHELTER BELT planted and the VIEW DECIDED once (feature 287 M6: the belt's inner face is the last thing that sets the frame; `plan.view` is what `stage_frame` crops to), then scrub and rough grazing, thrown within that view |
| 15 | `stage_woodland` | woodland commons |
| 16 | `stage_windbreak` | the copse among the homes (the belt itself is planted in `stage_hinterland` since feature 287) |
| 17 | `stage_bamboo` | the bamboo stands, on seats the hinterland stage scanned (feature 133 T47) |
| 18 | `stage_crossings` | planks and decks over every way that crosses water; on a polder the ring-canal planks cluster on the settlement-side toe collector and skip the feeder, the far toe and the drain (`polder_crossing_caps`, feature 150) |
| 19 | `stage_sties` | a plain paddy hamlet's pig sties, each against a wall of its farmhouse or an outbuilding on the household's own plot, once the ways stand - in the homestead bundle it moved the seating and the web refused other maps (feature 374 wave 151, 0049) |
| 20 | `stage_washing` | washing places where a stream or ditch passes the houses, shared footings on the bank or a step at each farm channel's end, seated clear of every way and crossing (feature 374 wave 150, 0065) |
| 21 | `stage_frame` | crop to content, title, scalebar |
| 22 | `stage_notice` | the kosatsuba - **the last map FEATURE**, after even the frame (feature 154, 2026-08-29), on the GM's reasoning that day as the session recorded it: the humans who site a board look at what already stands and then decide. No recorded request or ruling holds his words; the rule is `research/questions/0190-notice-boards-kosatsuba.drawing.html`, "The board is the last thing placed, after the map is cropped to its frame". It reserves no ground and grows into none, so nothing is placed after it for it to displace |
| 23 | `stage_labels` | **the LABEL PHASE** - every caption on the map, seated against the finished sheet because where a label goes depends on what else is on the map (GM 2026-08-29, `specs/157-label-phase-and-notice-board-caption/request.md`, "The GM's request, verbatim (2026-08-29)"). No feature draws its own caption any more; `label()` queues and `Settlement.place_labels` drains, seating every searched caption by the ONE placer (`l7r/diagram/labels/`, feature 266: the cartographic standard). Draws no ink but text, reserves nothing, and so can only ever be last |

<!-- PROCESS: HOMESTEADS_PLACED_BEFORE_LANES.lanes_follow_houses -->
<!-- PROCESS: HOMESTEADS_PLACED_BEFORE_LANES.built_road_first -->
<!-- PROCESS: HOMESTEADS_PLACED_BEFORE_LANES.not_for_speed -->
**THE HOMESTEADS COME FIRST BECAUSE THAT IS HOW LANES WERE TRODDEN** (the GM, 2026-10-02, declining a
proposal to lay the lanes first and seat the houses along them for speed), `specs/503-top-level-tidy/rulings-2026-10-02.md`, "The homesteads come first because that is how lanes were trodden (2026-10-02)". It was tried before and made the seating harder, not easier;
and even a measured speedup would not justify drawing a village the way villages were not made. A paved road
is the exception the GM named - planned government projects that people then build around (`specs/503-top-level-tidy/rulings-2026-10-02.md`, "The homesteads come first because that is how lanes were trodden (2026-10-02)") -
so an Imperial road may come before the settlement that fronts it. The reader's version is at
`research/questions/0081-village-lanes.drawing.html`; do not propose lanes-first again.

The rule was settled by feature 128 (GM 2026-08-24, `specs/128-all-lanes-derived/gm-request.md`, "THE FEATURE, STATED PLAINLY BY THE GM (2026-08-24) - read this before anything else"); what that reorder taught is in [`lessons.md`](../lessons.md).
A lane drawn before the houses registers a no-build corridor the placer then
refuses seats against, whatever the lane represents.

<!-- PROCESS: HOMESTEAD_PLACED_WHOLE.whole_before_next -->
<!-- PROCESS: HOMESTEAD_PLACED_WHOLE.room_for_all -->
<!-- PROCESS: HOMESTEAD_PLACED_WHOLE.no_later_pass -->
**The rules that fall out of the order:**

- **Must not be drawn ON something?** Run AFTER it, or defer to the flush at the crop (the trees' canopy and the yard
  furniture draw there, against the complete map). Drawing early and letting
  the later feature paint over it hides the overlap instead of preventing it - which is exactly what
  the yashikirin used to do, leaving crowns geometrically under roofs while looking fine.
- **Must FILL ground that is left over?** Run AFTER placement and read the drawn features as
  obstacles. This is easy to get backwards, because getting it backwards does not fail loudly: a lane
  web laid before the houses competed for ground with the very houses it existed to reach - the
  pool clusters' long axes grew 15-97% and nothing measures sprawl.
- **Must RESERVE ground?** Run BEFORE placement AND register in a registry that the placer in
  question actually honors (see the asymmetry above).

**Changing any of this deserves a design pass first.** Read the paths above and settle the ordering
on paper before editing - the failure mode is discovering the sequence one gate failure at a time,
which is what turned a small rule into four fix-fail-read cycles. If a change needs a feature to
move between stages, say so explicitly in the commit: stage moves are the changes most likely to
have effects far from the diff.

## CENTER vs FOOTPRINT: the three ways placement and the checks disagree

<!-- PROCESS: CLEARANCE_JUDGED_BY_FOOTPRINT.gap_by_outline -->
<!-- PROCESS: CLEARANCE_JUDGED_BY_FOOTPRINT.one_outline -->

The GM, 2026-07-26, after the overlap matrix kept finding things the placer had allowed, `specs/503-top-level-tidy/rulings-2026-07-26.md`, "CENTER vs FOOTPRINT: the three ways placement and the checks disagree (2026-07-26)". There turned out to be **three**
distinct disagreements. Know which you are looking at before you touch anything.

1. **Center-tested keep-outs (UNDER-restrictive -> overlaps).** Fixed by SPLITTING the registry: `hard_polys` (crop,
   pond, bog, a field's own ditches) is tested against the whole footprint; `block_polys` keeps the center test.
   **Do not merge them back**: `block_polys` also holds SOFT reservations (caption bands, aprons, fence standoffs)
   that a footprint routinely overhangs by a few px, and footprint-testing them all was tried and cost maps their
   wells. The honest reading of what is left: those polygons are drawn as keep-out plus slack, with the center test
   handing the slack back; the principled fix is to shrink them to the true keep-out and footprint-test, a pool-wide
   re-tune.
2. **Circumscribed-circle collision (OVER-restrictive -> wasted ground).** Against `placed` and `grove_rects`, the
   urban `_fits` uses half-diagonal circles, not real footprints - it never permits an overlap, but wastes up to ~2x
   the spacing. **Do not swap it for an axis-aligned box test on its own**: the circle is rotation-invariant, and that
   is what absorbs item 3 for rotated buildings; the naive swap turned a clean gate into five failures, two of them real
   overlaps. Item 3 first, then a real `sat_overlap` on real corner quads.
3. **Placement tests a DIFFERENT footprint than the one drawn.** The fix is for the placer to test the size, position
   and ROTATION it is going to DRAW. Done for the hamlet bundle in feature 121: the divergence was the rake alone
   (`_house_rot`'s +/-5 deg, up to 2.56 px of corner), fixed in the placer, in `_on_a_tread` (which had passed rotation
   0), in the check (which had built its own axis-aligned corners beside `rect_corners`), and in the renderer (which
   rounded `rotate()` to whole degrees). One measurement, not several: a check that re-derives the footprint has the
   defect it is meant to catch.

**The general lesson.** A point test is right for a SCATTER (each tuft is a point) and wrong for
anything with an extent. A tiler sampling a cell's center and four corners let a small keep-out against an edge
MIDPOINT slip between them - that is how a wellhead ended up 1 px inside a hatake plot. Region-vs-region helpers
(`quad_hits_poly`, `quad_hits_seg`, `point_quad_dist`) exist; use them rather than adding sample points.
