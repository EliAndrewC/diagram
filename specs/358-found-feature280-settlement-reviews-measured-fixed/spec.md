# Feature Specification: Map-moving fixes the settlement-reviews found, measured and not yet fixed (one re-roll wave)

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-10-08 (filed); specified 2026-12-01

**Status**: Open - specified 2026-12-01 (the orchestration shakedown, with 346)

**Affects**: hamlet

**Approved**: the GM, 2026-12-01, "let's do both the two features you suggested, the small one and the slightly larger one. But let's wait until this current feature is completely closed out" (and "we can work both features at once as a test of the orchestration")

**Input**: deferred work, filed by feature 330 when the GM retired it as a directory of its own listings (2026-10-08): *"Everything that is there should instead become an unimplemented spec kit feature."*

**Request**: `request.md`, "The GM's request" (2026-12-01). Its note: the filed entry's file paths and figures predate the Rust port
(features 444, 449) and are re-measured on today's engine before anything is built against them.

**Why one feature** (2026-10-10): every item here moves every map and owes a pool re-roll and its review; done together they are
one wave instead of six (355, 356, 359, 360 and 362 carried below; this feature's own entry was feature 280's review findings).
Merged at the GM's word, 2026-10-10: "Yes, please." Each measurement predates later re-rolls - re-measure before fixing.

## Today's engine (observed 2026-12-01)

The engine is Rust (features 444, 449); the Python modules the entries name are deleted. Two facts bound this wave:

- The hamlet driver's record lists the stages it runs: `water_frame`, `field`, `seat`, `waterward` (every pool hamlet's
  `<name>.driver.json`, `stages`). The stages after `waterward` - `homesteads`, `track`, `appurtenances`, and the `ways` and `law`
  only they use - are parked (`rust/parked/`): nothing compiles or draws them.
- A parked stage is not resumed without the GM. The GM, 2026-11-21 (`docs/gm-rulings.md`, "Stop before homesteads, and talk
  first"): *"When you get to the point where you have ported everything else and then we're ready to go back to homesteads, then
  don't actually proceed. Why don't you go ahead and stop, and then we can talk more after everything else is done before you get
  started on that."*

So an item whose behavior lives in a parked stage cannot be re-measured or built on today's engine. Which items those are is each
item's first step to establish (FR-000), not this section's. The dike ponds and the polder ring's corners are drawn by the live
`field` stage and the driver today.

## User Scenarios & Testing

### User Story 1 - Each finding is settled on today's engine (Priority: P1)

The GM reads, for each of the ten findings below, what today's engine measures: gone (closed with the measurement), still there
(fixed by its sketch), or not drawn by today's engine (left open, its stage parked).

**Why this priority**: every figure in the entries predates the port; building against them would fix what may no longer be broken.

**Independent Test**: each item's section of this spec carries a dated re-measurement on today's engine and its outcome.

**Acceptance Scenarios**:

1. **Given** an item whose defect today's engine no longer shows, **When** its first step re-measures it, **Then** it closes with
   that measurement and nothing is built.
2. **Given** an item whose behavior lives in a parked stage, **When** its first step finds no such thing drawn, **Then** it is
   neither built nor closed (FR-000, outcome 3).

### User Story 2 - The fixes land as one re-roll (Priority: P2)

The GM sees the pool re-rolled once with every fix built here, and the re-rolled maps reviewed, instead of one re-roll a fix.

**Why this priority**: the reason the items are one feature ("one wave instead of six").

**Independent Test**: one re-roll of the pool hamlets after the last fix, its reviews recorded, the pool gate green.

**Acceptance Scenarios**:

1. **Given** at least one item built, **When** the wave ends, **Then** the five pool hamlets are re-rolled on the engine with every
   built fix in, and reviewed (FR-011).
2. **Given** no item built, **When** the wave ends, **Then** no map moves and no re-roll is owed (FR-011).

### Edge Cases

- An item partly gone (one map clear, another not): the item is still there; its fix is built and the clear map's figure recorded.
- An item whose sketch offers two routes: the simpler is taken and named as the drafter's choice (FR-006, FR-007, FR-009).

## Requirements

### Functional Requirements

- **FR-000** (every item's first step): each item below MUST first be re-measured on today's engine, on the measurement its entry
  names, the method and date recorded in this spec beside the item. The outcome is one of three:
  1. **Gone**: the defect does not show (fixed by the port or a later re-roll) - the item closes with its measurement; nothing is
     built (the dispatch's rule, 2026-12-01).
  2. **Still there**: the fix in the item's requirement is built.
  3. **Not drawn**: the behavior lives in a parked stage, so today's engine draws nothing to measure - the item is neither built nor
     closed; its section records that and the stage, and it stays open here for whichever feature resumes that stage. No requirement
     of this spec resumes a parked stage. EXCEPTION E1, for `spec-fidelity` to rule on: the drafter's choice, not the GM's - his
     2026-12-01 words approve the wave, his 2026-11-21 ruling forbids resuming a parked stage without talking first, and outcome 3
     is the drafter's reading of the two together; the session asks the GM if any item lands there.
- **FR-001** (the privy's sun-side share): measured as filed - per pool hamlet, the share of privies standing in the sun-side
  sector (bearing 112.5-202.5 from the nearest house) against the ruled 0.727. If still under, the realized share MUST be written in the map's record beside the target, and the
  seating MUST walk the sector's bearings before its radii (the sketch); the pass bar, every map's realized share at or above 0.727,
  is the drafter's choice (the entry names the shortfall as the defect, not a bar).
- **FR-002** (the entrance board inside the last junction): measured as filed - per pool hamlet, the board's distance along the
  connector against the outermost junction's. If any board stands inside a junction, every entrance board MUST stand at or beyond
  the connector's outermost junction (the sketch), so no household joins beyond it.
- **FR-003** (a dike pond's water shrunk, not offset): measured as filed - on Kuwabata's dike ponds, the bank's width (parcel edge
  to water edge) along each side, its range and median against the inset, and the same for each mulberry row loop. If the bank
  still runs thin on the long sides and fat at the ends, the water and each row loop MUST be the parcel offset inward by the inset
  (a polygon buffer, the sketch), and the water's share of the parcel re-measured and recorded (the sketch's "re-measure the share";
  no target is stated, so it is recorded, not judged). "Still runs thin": a side's bank more than `1 ft` (GUESS, a knob) from the
  inset, the rounded corners excepted - EXCEPTION E2, for `spec-fidelity` to rule on: today's ponds round their corners, where a
  bank is wider by construction.
- **FR-004** (the bath room beside the main door): measured as filed - on each hamlet whose bath seat is `main_door` (Kuwabata,
  Sawada), where the record says each bath is drawn. If any is drawn at another seat, the bath MUST be drawn beside the main door,
  lapping the work yard's corner under the eaves (the sketch: "the yard's keep-out is a guess, the seat is not").
- **FR-005** (houses walking several times the straight distance): measured on the engine's own way graph (the sketch's first
  step), per house, the walk to the way out over its straight distance. If a walk exceeds `2.0` times its chord (GUESS, a knob:
  the filed figures put Mizuguchi's 1.46 as cleared and Kuwabata's 3.69 and Inashiro's 2.81 as not), a detour test MUST re-route
  the way, so no house's walk exceeds that ratio (the sketch).
- **FR-006** (356, two ways meeting where the material changes): measured as filed - on each polder map, every joint where a pond
  canal or ring toe meets the drain trunk: the gap between their ends and between their centerlines, and their widths. If a joint
  still ends short and off the drain's line, the toe MUST end ON the drain's centerline (the sketch's first route; taken over the
  taper as the simpler, the drafter's choice), and a `glyph-check` of the joint at 7x (the zoom the entry judged at) MUST NOT read it
  as a cap stuck on a pipe - the glyph-check as this item's judge is the drafter's choice, not the entry's.
- **FR-007** (359, a far-row farm's grove and its holding strip): measured as filed - on Kashikawa's far-row farms, the open ground
  between each grove's outer edge and its holding strip. If a gap remains, the strip MUST start at the lot's back edge as drawn (the
  grove band's outer edge along the normal) - the sketch's first route, taken as the simpler (the drafter's choice); its second
  route (turning the farm to the street) would first owe the record's answer to "does a planned row's house face its street or the
  south?", searched by a research-pass (the research switch is open) if `spec-fidelity` rules that route instead.
- **FR-008** (359, a carried-on spur's end at full precision): measured as filed - over the pool, the lane points written at more
  than one decimal. If any, every lane point MUST be written at one decimal, as every other lane point is (the sketch).
- **FR-009** (360, a tree run crossing water off square): measured as filed - over the pool and cohort seeds 1-20, the runs refused
  by the lane law's `bends` and the seats the seating refuses for a kinked corridor. If such seats are still refused, the pad either
  side of a water crossing MUST be sized from the crossing angle (the squared leg's own length) - the sketch's first route, taken as
  the simpler (the drafter's choice) - with the seats offered and refused measured on the cohort before and after, and still none
  shipped kinked.
- **FR-010** (362, the connector leaving through the belt's windward corner): measured as filed - per pool hamlet and over the
  cohort, the belt clumps near each connector and the bearing it leaves at, against the windward arc. If a connector still leaves
  windward, the connector's exit search MUST prefer a dry bearing through the belt's lee or flank arc, falling back to the windward
  arc only where no other is dry (the sketch), asked of the whole cohort.
- **FR-011** (the wave's end): after the last item is settled, if any item was built, the five pool hamlets MUST be re-rolled once
  on the engine with every built fix in, the cohort rolled, and the re-rolled pool reviewed: the `glyph-check` each redrawn element
  owes (detected, `docs/reviews.md`) and a `settlement-review` of each pool hamlet the wave moved - the filed "a pool re-roll and its
  review", read as the whole-map review (the drafter's choice). If no item was built, no re-roll is owed.
- **FR-012** (the research a fix rests on): before a still-there item's fix is built, each rendering or physical decision it
  rests on that the record does not settle - the Decisions Recorded rows classed guess, among them the board's place (FR-002), the
  yard's keep-out (FR-004) and the connector's crossing of the belt (FR-010) - MUST be searched by a `research-pass` (the research
  switch is open: `request.md`, "a research question is searched, not deferred"), or drawn as a best guess labeled `UNRESEARCHED`
  only where the root `CLAUDE.md` allows it (a new rendering decision no other code builds on and not likely visibly wrong). The
  `2.0` ratio (FR-005) and the `1 ft` tolerance (FR-003) are measuring knobs, not rendering decisions, and owe no search.
- **FR-013** (355): not done here - feature 355 built it (2026-10-11), as its carried copy below records.

## Success Criteria

- **SC-001** (FR-000): each of FR-001 to FR-010 carries a dated re-measurement on today's engine and one of the three outcomes in
  this spec before anything is built against it.
- **SC-002** (FR-001 to FR-010): each item built meets its requirement's measure on every pool hamlet it applies to (and on the
  cohort where its requirement names it), measured after the re-roll.
- **SC-003** (FR-011): where any item was built, the pool is re-rolled once, its owed reviews pass, and the pool gate is green; where
  none was, no map moved.
- **SC-004** (FR-000 outcome 3): every item left open names its parked stage, and no parked stage was resumed.
- **SC-005** (FR-012): every guess a built fix rests on carries a `research-pass` finding or an `UNRESEARCHED` label, recorded at its
  claim, before the fix lands.

## Decisions Recorded

| Decision | Class (accurate / deviation / guess) | Why | Recorded at |
|---|---|---|---|
| The privy's sun-side sector and its 0.727 share | as ruled before this feature, unchanged | the entry's "ruled 0.727" | the claim at the privy's seating |
| The entrance board at or beyond the outermost junction | guess - a household passes the board's face, not its back | the entry's sketch | the claim at the board's seating |
| A dike pond's water and row loops offset by one inset | guess for the inset, geometry for the offset | `research/questions/0018-dike-ponds-fish-ponds-ringed-by-mulberry-dikes-sangji-yutang.drawing.html`, one bank width every side | the claim at the pond's water |
| The bath lapping the yard's corner under the eaves | guess - the yard's keep-out | the entry: "the yard's keep-out is a guess, the seat is not" | the claim at the bath's seating |
| The detour ratio, `2.0` | guess (a knob) | no figure stated; between the filed cleared and uncleared walks | the claim at the detour test |
| The toe ending on the drain's centerline | drawing convention | the way the feeder/lateral junctions already read | the claim at the polder ring's corner |
| The holding strip starting at the grove's edge | accurate | homesteads/157: "house lot, then field" | the claim at the strip |
| The crossing's pad sized from its angle | geometry | the lane law's `bends` unchanged | the claim at the rejoin |
| The connector leaving through the belt's lee or flank | guess | `research/questions/0072-shelter-belts-on-a-villages-windward-side-bofurin.drawing.html` records the lane's crossing as a GUESS, old entrances on the grove's open side | the claim at the connector's exit search |

## Exceptions named for `spec-fidelity`

- **E1** (FR-000 outcome 3): an item in a parked stage is neither built nor closed.
- **E2** (FR-003): the rounded corners excepted from the bank's measure.

## Out of scope

- Resuming any parked stage (the GM, 2026-11-21).
- 355's hue taper (done by 355).
- Any fix the entries do not sketch.

## History: the entry, as filed

Kept as each item's history (2026-10-08); its paths and figures predate the Rust port, re-measured by FR-000.


- **The privy's sun-side share is under the ruled 0.727 on every scripted map** - re-measured 2026-10-07 (bearing 112.5-202.5
  from the nearest house): Inashiro 6 of 13, Kashikawa 4 of 17, Kuwabata 9 of 14, Mizuguchi 5 of 11, Sawada 7 of 17; the
  shortfall predates feature 280. Sketch: record the realized share in `meta` beside the target and walk the sector's
  bearings before its radii.
- **Sawada's entrance board stands inside the last junction** on the connector (re-measured 2026-10-07: the board 36 ft
  along it, a join at 50 ft; Inashiro, where the 280 review found it, is now clear): a household joins beyond it and passes
  within sight of the board, not by its face. Sketch: seat the entrance board at or beyond the outermost junction.
- **A dike pond's water is its parcel shrunk toward its center, not offset inward** (`landuse.py`, `s_w = 1 - DIKEPOND_WATER_INSET /
  apo`; `features.py` `_rounded_pond` the same): measured on Kuwabata's 29 ponds (settlement-review, 2026-09-29) the bank runs
  7-35 ft (p50 18.5) round a 23 ft average, thin on a long pond's sides and fat at its ends, and the four mulberry rows crowd the
  thin sides. Sketch: offset the parcel inward by the inset (a polygon buffer) for the water and each row loop, and re-measure
  the share.
- **A bath room beside the main door is never drawn**: the work yard covers the front wall on every scripted house, so a hamlet
  whose seat is `main_door` (Kuwabata, Sawada) draws its bath rooms at the next seat, and `meta.bath_seats_drawn` says so
  (re-measured 2026-10-07: Kuwabata `floored_rooms` 2 and `stable_end` 3, Sawada `stable_end` 5, none at the door).
  Sketch: let the bath lap the yard's corner under the eaves beside the door - the yard's keep-out is a guess, the seat is not.
- **Some houses walk several times the straight distance to the way out** (the 280 round-5 review measured Mizuguchi's two east
  houses at about four times; re-measured 2026-10-07 on an approximate lane graph - ends within 8 px joined, each house tied
  to its nearest lane vertex - Mizuguchi's worst is now 1.46, Kuwabata's 3.69 (981 ft for 266) and Inashiro's 2.81 (550 for
  196)). Sketch: re-measure on the engine's own way graph first; if it holds, a detour test in `ways/sweeps.py` re-routes a
  way whose walk exceeds a ratio of its chord.

## Carried: the other map-moving fixes from reviews

Carried word for word on 2026-10-10 (the GM, 2026-10-10: "Yes, please.", on the session's proposal to merge them); each old feature reads `Superseded by 358`. At specification (2026-12-01) each carried entry's filing lines (its Status, Affects and Input, and the line asking for a full spec) were dropped; its measurement and sketch stand as filed.

### 355 - What a reader takes for the river at the tap: the width and the hue (feature 230 pass 12, 2026-09-13)

**Taken out of this wave 2026-10-11**: done by feature 355 itself, reopened at the GM's word (the goal of the session "Diagram magistracies" named 355); the hue taper is built there - this wave does not do it again.

#### The entry, as filed

**Measured** (Sawada): the head race leaves the brook at `#6C9CBE` (128,167,191) - darker and more saturated than the
brook's own `#9CB4C8` (168,187,199) - and at 6.0 px against the brook's 7, so it is 86% of the trunk's width. At 9x the
dug ditch can read as the principal watercourse. The mouth half is done (269 B22: the race now opens out of the brook's
bank, research/contents.json#water 310, `hamletgen/water/brook.py` `open_race_mouth`); the width and the hue are what remain.
**Mechanism**: both widths are the water-width ladder's own figures, drawn by RANK rather than discharge, and the hues
are the supply/brook pair every map uses; changing either for this junction trades a junction-scale misread for a
map-scale one. **Sketch**: judge the new mouth at 9x in a settlement-review first; only if the race still reads as the
river, taper its first ~30 ft from the brook's hue to its own.

### 356 - Two ways that meet where the material changes (feature 230 pass 12, 2026-09-13)

#### The entry, as filed

**Measured** (Kuwabata, the polder ring): at the SE corner the e_toe pond canal ends at (2699.2, 2186.1) with a rounded
cap at its 3.0 ft tail width while the drain trunk starts at (2702.2, 2185.6) at 5.0 - centerlines 2.5 ft apart, widths
2 ft apart, and since feature 230 in two different inks. The SW corner is the same joint. The strokes overlap, so there
is no gap; what a reader sees at 7x is a blue cap stuck on the end of a wider gray pipe. Re-measured 2026-10-07: three
such joints on Kuwabata, a 5.0 ft stroke meeting a 3.0-3.4 ft one with ends 3.0 px apart.

**Sketch**: end the toe ON the drain's centerline rather than 3 ft short and 2.5 ft off, or taper the drain's head to
the toe's width where they meet, the way the feeder/lateral junctions already read. Both are changes to the polder ring
builder's corner, which every polder map draws.

### 359 - Found by feature 291's settlement-reviews (2026-09-30), measured and left

#### The entry, as filed

- **A far-row farm's grove and its holding strip do not meet** (Kashikawa, nitpick F1 of the passing round). The grove is
  square to the page (the house faces south) and the strip square to the street (-59 degrees), so a wedge of open scrub
  26-56 ft wide at its nearest lies between them on all 11 far farms; at fit zoom the holdings read as one field block
  behind the row rather than as the back of each lot. No norm sets a gap (homesteads/157: "house lot, then field").
  Sketch: start the strip at the lot's back edge as drawn (the grove band's outer edge along the normal), or turn the
  farm's frame to the street on a street laid first - the latter a question for the record first (does a planned row's
  house face its street or the south?).
- **A carried-on spur's end is written at full float precision** (Sawada, nitpick of the passing round; re-measured
  2026-10-07: 112 unrounded lane points on Kashikawa, 100 on Mizuguchi, so possibly wider than `carry_on` alone):
  `ways/bund.carry_on` draws `[q, *step]` unrounded where every other lane point is rounded to one decimal. Sketch: round
  the step's points in `carry_on` as `commit_lane` does. An engine change, so it waits for the next feature that re-rolls
  the pool rather than re-keying a reviewed one.

### 360 - OPEN 2026-09-30 (feature 287): a tree run crossing water more than ~18 deg off square is refused, not straightened

#### The entry, as filed

`hamletgen/ways/tree.py:rejoined` pads a run 4 ft (`REJOIN_PAD_FT`) either side of a water crossing before the
crossing is squared, which leaves two elbows of about 70 deg some 21 ft apart on any run crossing more than about 18 deg
off square; the lane law's `bends` then refuses it. On rolled maps the seating's `tree.admits` refuses such corridors
before any is drawn, so nothing ships kinked (0 `bends` over the pool and cohort 1-20) - but the seating may be turning
down seats a straighter rejoin would keep. Sketch: size the pad from the crossing angle (the squared leg's own length),
or square the crossing before rejoining; measure seats offered and refused on the cohort before and after. Moves maps.

### 362 - OPEN 2026-09-30 (feature 293 on 291): the connector may leave through the belt's windward corner

#### The entry, as filed

**Measured**: the 293 review found Inashiro's connector leaving through the windbreak's north-west apex, about 13 degrees
off the north-west wind. Re-measured 2026-10-07: Inashiro's now leaves south-west, but Kuwabata's runs through the belt -
27 belt clumps within 40 px of its connector, centered 141 degrees from the cluster (about north-west).
**Mechanism**: the connector's dry-exit search (`ways/track.py`, `connector_through`, `dry_exit.py`) scores bearings by dry,
clear ground and has no preference for the belt's open side. research/questions/0072-shelter-belts-on-a-villages-windward-side-bofurin.drawing.html records the lane's crossing as a GUESS and the old entrances found as standing on the grove's open side (Tonami;
the Huizhou water mouths). **Sketch**: among the dry bearings the sweep admits, prefer the one that leaves through the
belt's lee or flank arc (`plan.windward`), and fall back to the windward arc only where no other is dry - asked of the
whole cohort, since it moves every map whose connector currently leaves windward.

## Review history
