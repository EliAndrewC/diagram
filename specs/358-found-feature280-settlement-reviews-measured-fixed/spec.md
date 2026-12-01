# Feature Specification: Map-moving fixes the settlement-reviews found, measured and not yet fixed (one re-roll wave)

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-10-08 (filed); specified 2026-12-01; narrowed 2026-12-01

**Status**: Open - narrowed 2026-12-01 to the two items today's live stages draw, the dike pond (FR-003) and the polder corner
(FR-006). Every other item needs a parked stage, and the GM's ruling of 2026-11-21 (`docs/gm-rulings.md`, "Stop before homesteads,
and talk first") holds every parked stage until the GM and the session talk, so those items are held, not specified (the section
"Held: needs a parked stage"). The narrowing is the session's, not the GM's; the session is asking the GM. Specified 2026-12-01
(the orchestration shakedown, with 346).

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

- The hamlet driver's record lists the stages it ran (each pool hamlet's `<name>.driver.json`, `stages`; the records dated
  2026-11-28, read 2026-12-01): Kuwabata, the polder, ran `water_frame`, `field`, `seat`, `waterward`; Inashiro, Kashikawa,
  Mizuguchi and Sawada ran `water_frame`, `field`, `sink`, `seat`, `hem` (`rust/phases/src/driver.rs:849-868`,
  `rust/phases/src/sink.rs`, `rust/phases/src/hem.rs`). Those stages are the live ones, under `rust/phases/src/`. The
  `homesteads`, `track`, `appurtenances`, `ways` and `law` stages are parked (`rust/parked/src/`): nothing compiles or draws
  them.
- A parked stage is not resumed without the GM. The GM, 2026-11-21 (`docs/gm-rulings.md`, "Stop before homesteads, and talk
  first"): *"When you get to the point where you have ported everything else and then we're ready to go back to homesteads, then
  don't actually proceed. Why don't you go ahead and stop, and then we can talk more after everything else is done before you get
  started on that."*

So an item whose behavior lives in a parked stage cannot be re-measured or built on today's engine. The dike ponds and the polder
ring's corners are drawn by live code today: Kuwabata's record's `ink_classes` hold `fish pond`, `fry pond`, `mulberry dike`,
`pond canal`, `drainage ditch` and `perimeter dike`, drawn by `rust/phases/src/field/landuse.rs` (the ponds) and
`rust/phases/src/field/polder.rs` with `rust/phases/src/driver/polder.rs` (the ring and its pond canals, `e_toe` among them).
Every other item is held (the Held section), with no requirement here, on the evidence below.

**The split's search** (2026-12-01, in this clone): each pool hamlet's `<name>.driver.json`, its `ink_classes` (what the map
drew); and, per term and per tree, `grep -rli <term> rust/phases/src --include=*.rs | wc -l` and the same over
`rust/parked/src`. Files hit, live / parked: `privy` 0 / 15, `bath` 0 / 8, `connector` 0 / 17, `dry_exit` 0 / 9, `rejoin`
0 / 2, `carry_on` 0 / 0, `kosatsu` 1 / 0, `notice` 1 / 1. The broad terms `homestead` (5 / 35), `grove` (6 / 29), `belt`
(10 / 2) and `lane` (28 / 55) hit live code too, so they are not taken as evidence; the rows that need a house, a lane, a grove
or a belt rest on the `ink_classes`. No record's `ink_classes` holds a house, privy, bath, notice board, lane, connector, belt
or farm grove. The parked files named below are among the hits, not all of them.

| Held item | What it needs, not drawn today | Where its code lives |
|---|---|---|
| The privy's sun-side share | privies and the houses they are measured from | `privy`: no live hit; parked `rust/parked/src/homesteads/fixtures.rs` and others under `homesteads/` |
| The bath beside the main door | bath rooms and the houses' work yards | `bath`: no live hit; parked `rust/parked/src/homesteads/fixtures.rs`, `bundle.rs`, `lots.rs` |
| Sawada's entrance board | the notice board and the connector it stands on | `kosatsu` and `notice` hit live only `rust/phases/src/driver/plan.rs` (the knob `kosatsuba_siting` rolled, line 72; the knob table, line 17); no record draws a notice board. Parked: `rust/parked/src/law/routes.rs` (the route from the notice board's handover). `connector`: no live hit; parked `rust/parked/src/ways/track.rs` (`connector`) |
| The walk ratio | houses and the way graph | no house and no lane in any record's `ink_classes`; the houses are parked `rust/parked/src/homesteads.rs`, the ways `rust/parked/src/ways/` |
| 359, the grove and the strip | far-row farms, which are homesteads | no farm grove and no house in any record's `ink_classes`; the farm's grove is parked `rust/parked/src/homesteads/row_seat.rs`, `wood.rs` |
| 359, the spur's precision | lane points | no lane in any record's `ink_classes`; `carry_on`: no hit in either tree |
| 360, the tree run | the rejoin of a run across water | `rejoin`: no live hit; parked `rust/parked/src/law/tree.rs` (`rejoined`, line 75) |
| 362, the connector | the connector's bearing search and the belt it leaves through | `connector` and `dry_exit`: no live hit; parked `rust/parked/src/ways/dry_exit.rs` (`connector_dry_exit`), `ways/through.rs` (`connector_through`), `ways/track.rs`; no belt in any record's `ink_classes`. Live `rust/phases/src/seat/exit.rs` finds the seat's dry way out and draws none |

## User Scenarios & Testing

### User Story 1 - Each live item is settled on today's engine (Priority: P1)

The GM reads, for each of the two items live stages draw - the dike pond (FR-003) and the polder corner (FR-006) - what today's
engine measures: gone (closed with the measurement) or still there (fixed by its sketch).

**Why this priority**: every figure in the entries predates the port; building against them would fix what may no longer be broken.

**Independent Test**: each of FR-003 and FR-006 carries, beside it in this spec, a dated re-measurement on today's engine and its
outcome.

**Acceptance Scenarios**:

1. **Given** a live item whose defect today's engine no longer shows, **When** its first step re-measures it, **Then** it closes
   with that measurement and nothing is built.
2. **Given** an item that needs a parked stage, **When** the wave runs, **Then** it is neither measured, built nor closed: it stays
   in the Held section, its entry word for word, until the GM's words lift it.

### User Story 2 - The fixes land as one re-roll (Priority: P2)

The GM sees the pool re-rolled once with every live fix built here, and what those fixes moved reviewed, instead of one re-roll a
fix.

**Why this priority**: the reason the items are one feature ("one wave instead of six").

**Independent Test**: one re-roll of the pool hamlets after the last live fix, the reviews of what it moved recorded, the pool gate
green.

**Acceptance Scenarios**:

1. **Given** FR-003 or FR-006 built, **When** the wave ends, **Then** the pool hamlets are re-rolled once on the engine with every
   built fix in, and what the built fixes moved is reviewed (FR-011).
2. **Given** neither built, **When** the wave ends, **Then** no map moves and no re-roll is owed (FR-011).

### Edge Cases

- An item partly gone (one map clear, another not): the item is still there; its fix is built and the clear map's figure recorded.
- An item whose sketch offers two routes: the simpler is taken and named as the drafter's choice (FR-006).

## Requirements

### Functional Requirements

The requirements are the two items live stages draw, under the ids the first spec gave them (FR-003, FR-006), with the wave's end
(FR-011) and the research rule (FR-012) over those two. Every other item is held (the Held section); the first spec's FR-000,
FR-001, FR-002, FR-004, FR-005, FR-007 to FR-010 and FR-013 are removed at the narrowing (2026-12-01).

- **FR-003** (a dike pond's water shrunk, not offset; live, as Today's engine records): its first step MUST re-measure it on
  today's engine, as filed - on Kuwabata's dike ponds, the bank's width (parcel edge to water edge) along each side, its range and
  median against the inset, and the same for each mulberry row loop - the method and date recorded in this spec beside the item.
  If the bank no longer runs thin on the long sides and fat at the ends, the item closes with that measurement and nothing is built
  (the port may already have fixed it). If the bank still runs thin on the long sides and fat at the ends, the water and each row
  loop MUST be the parcel offset inward by the inset (a polygon buffer, the sketch), and the water's share of the parcel
  re-measured and recorded (the sketch's "re-measure the share"; no target is stated, so it is recorded, not judged). "Still runs
  thin": a side's bank more than `1 ft` (GUESS, a knob) from the inset, each corner's rounding arc excepted - EXCEPTION E2, for
  `spec-fidelity` to rule on: today's ponds round their corners (`REACH_FT`, the code's GUESS, `rust/phases/src/field/landuse.rs`),
  where a bank is wider by construction. Only each corner's rounding arc, as drawn, is excepted, and the least ponds and the
  rows on the parcel's line PE1 names, and the crowns at a parcel's reflex corners E3 names, judged from their own side's line
  (the Exceptions section). Every side's straight run, the
  ends included, is measured against the inset. A side with no straight run is reported by name, not excepted: where its two
  corners' arcs meet, the meeting point is both ends of a straight run of no length, measured against the inset like every
  other run's ends (E3's ruling, round 3).
  - **Re-measured 2026-12-01: closed, nothing built** (358 T01, `research.md` R1, at commit `6619053eae`, and pond 12 side 1's
    meeting point by 358 T04, R1, at commit `1db53554c8`; method: a throwaway
    test rolling Kuwabata's spec through `driver::roll` and reading the polder stage, the roll's `ink_classes` checked equal to
    the record of 2026-11-28, its source pasted whole in R2, its output in `measure/t01-kuwabata-output.txt`).
    - The bank: 232 figures, both ends of every side's straight run on all 22 ponds, pond 12 side 1's run of no length
      included, each 43.884 ft against the inset of 43.884 ft, long sides and short alike (observed 2026-12-01, method: T01's
      throwaway test, the meeting point's branch changed as below). None is more than `1 ft` from the inset.
    - Pond 12 side 1 (a short side, 113.5 ft, observed 2026-12-01, method: T01's throwaway test) has no straight run, its two
      corners' arcs meeting at one point on the water's side: reported here by name (E2). T01's test skipped that point (its
      `dist(a, b) < 1e-6` branch, `continue`) and gave it no figure, so it was measured again (E3's ruling, round 3): its
      distance from parcel side 1's line is 43.884 ft against the inset of 43.884 ft (observed 2026-12-01, method: T01's
      throwaway test restored from R2's pasted source, that branch falling through to `line_dist` instead of `continue`, run at
      commit `1db53554c8` and removed; the change and its output in `research.md` R1). It is taken into the closing test and is
      within `1 ft` of the inset, so FR-003 closes with it.
    - The rows: today's rows are crowns stationed along an offset ring, not drawn loops, so each crown is measured against its
      row's offset (plan M2's reading of "each mulberry row loop", the drafter's, not the entry's). 24,540 crowns on a side's straight run, in 7 rows at offsets 3.135 to 40.750 ft, each row's range exactly its
      offset on long sides and short (observed 2026-12-01, method: T01's throwaway test); none is more than `1 ft` off. The
      118 crowns whose nearest point of the parcel's line is a corner, all at reflex corners of merged pairs, each stand on
      their row's offset from their own side's line (largest residual 0.000 ft, observed 2026-12-01, method: T01's throwaway
      test). Measured to the corner point, 17 of them stand more than `1 ft` farther than their offset, the bank wider there,
      never thinner: pond 8 corner 2, up to 3.962 ft, and pond 12 corner 2, up to 1.694 ft (observed 2026-12-01, method:
      T01's throwaway test). They stand outside the closing test, judged from their own side's line (E3, ruled legitimate).
    - PE1: 0 least ponds and 0 rows on the parcel's line (observed 2026-12-01, method: T01's throwaway test, asking
      `ponds::held` and `ponds::pushed_in` with the roll's inset and offsets). The closing rests on no PE1 exception.
- **FR-006** (356, two ways meeting where the material changes; the polder ring's corner, live, as Today's engine
  records): its first step MUST re-measure it on today's engine, as filed - on each polder map, every joint where a pond canal or
  ring toe meets the drain trunk: the gap between their ends and between their centerlines, and their widths - the method and date recorded in this spec
  beside the item. If no joint still ends short and off the drain's line, the item closes with that measurement and nothing is
  built. If a joint still ends short and off the drain's line, the toe MUST end ON the drain's centerline (the sketch's first route;
  taken over the taper as the simpler, the drafter's choice), and a `glyph-check` of the joint at 7x (the zoom the entry judged at)
  MUST NOT read it as a cap stuck on a pipe - the glyph-check as this item's judge is the drafter's choice, not the entry's.
  A column creek's mouth on the drain is judged by its drawn end, and neither closes nor builds this item (PE2, the Exceptions
  section).
  - **Re-measured 2026-12-01: closed, nothing built** (358 T01, `research.md` R2; on Kuwabata, the one polder map, as Today's
    engine records; the same run, commit and throwaway test as FR-003's, reading every channel whose end lies within its own half width plus the drain's of the drain's centerline: 8
    joints). Both toes, `w_toe` and `e_toe`, end 0.000 ft from the drain's end and 0.000 ft from its centerline, each drawn
    6.202 ft wide against the drain's 6.202 ft (observed 2026-12-01, method: T01's throwaway test): the ring's corner is one
    continuous channel. The `outfall_join` is reported, not judged.
  - The column creek mouths (PE2): two drawn ends stop short of the drain's centerline past `0.1 ft`, column #4 by 0.133 ft
    and column #7 by 0.441 ft (observed 2026-12-01, method: T01's throwaway test, the drawn end as the course end plus the
    cap's half width). One `glyph-check` read both at 7x and at fit zoom on the render of `kuwabata.driver.svg` and read no
    gap at either (observed 2026-12-01, method: 358 T03's `glyph-check` at 7x, `research.md` R2). So neither is a defect
    (XIV): no fix is owed, and T08 restates the claim at `field::polder::ditches` to what is drawn. They neither close nor
    build FR-006 (PE2).
- **FR-011** (the wave's end): after FR-003 and FR-006 are settled, if either was built, the pool hamlets MUST be re-rolled once on
  the engine with every built fix in, and what the built fixes moved reviewed: the `glyph-check` each element they redrew owes
  (detected, `docs/reviews.md`) and a `settlement-review` of each pool hamlet whose map they moved - the filed "a pool re-roll and
  its review", read as the whole-map review of each moved map (the drafter's choice). The first spec also rolled the cohort; that is
  dropped here, the drafter's choice, as the only items measured on the cohort are held. If neither was built, no re-roll is owed.
- **FR-012** (the research a fix rests on): before a still-there item's fix is built, each rendering or physical decision it rests
  on that the record does not settle - the Decisions Recorded rows classed guess - MUST be searched by a `research-pass` (the
  research switch is open: `request.md`, "a research question is searched, not deferred"), or drawn as a best guess labeled
  `UNRESEARCHED` only where the root `CLAUDE.md` allows it (a new rendering decision no other code builds on and not likely visibly
  wrong). The `1 ft` tolerance (FR-003) is a measuring knob, not a rendering decision, and owes no search.

## Success Criteria

- **SC-001** (FR-003, FR-006): each carries a dated re-measurement on today's engine and its outcome (closed or built) in this spec
  before anything is built against it.
- **SC-002** (FR-003, FR-006): each item built meets its requirement's measure on every pool hamlet it applies to, measured after
  the re-roll.
- **SC-003** (FR-011): where either item was built, the pool is re-rolled once, the reviews owed for what it moved pass, and the
  pool gate is green; where neither was, no map moved.
- **SC-004** (spec-wide) (the Held section): every held item stands there with its entry word for word and no requirement, and no parked stage
  was resumed.
- **SC-005** (FR-012): every guess a built fix rests on carries a `research-pass` finding or an `UNRESEARCHED` label, recorded at its
  claim, before the fix lands.

## Decisions Recorded

| Decision | Class (accurate / deviation / guess) | Why | Recorded at |
|---|---|---|---|
| A dike pond's water and row loops offset by one inset | guess for the inset, geometry for the offset | `research/questions/0018-dike-ponds-fish-ponds-ringed-by-mulberry-dikes-sangji-yutang.drawing.html`, one bank width every side | the claim at the pond's water |
| The toe ending on the drain's centerline | drawing convention | the way the feeder/lateral junctions already read | the claim at the polder ring's corner |

## Exceptions named for `spec-fidelity`

- **E2** (FR-003): each corner's rounding arc, as drawn, excepted from the bank's measure; every side's straight run, the ends
  included, measured; a side with no straight run reported by name, not excepted (round 1).
- **PE1** (FR-003; the plan's exception PE1, ruled legitimate by `spec-fidelity` on the plan in two rounds, each an exception
  from the build, worded here as the plan words its rulings):
  - **The least pond** (the plan's round 1): a pond whose parcel `ponds::held(ring, inset)` refuses (`None`), which `rounded`
    draws as the least pond, the parcel shrunk about its middle to a tenth (`LEAST_SHARE`; 0018's drawing page,
    `#least-pond`). The offset cannot be drawn where the bank is wider than the parcel or the water would fold over its bank,
    and on a sliver drawing it literally would bring back the water "thinner than the page's least pond" that 449 D8 recorded
    and fixed (`specs/449-rust-codebase/plan-done.md`).
  - **The row on the parcel's line** (the plan's round 2, a narrowing): a row whose offset `ponds::pushed_in(ring, offset)`
    refuses (`None`), where `landuse::shrunk` falls back to the ring. `pushed_in` refuses only where the offset ring turns
    inside out or grows (`rust/phases/src/field/ponds.rs`), so the parcel cannot hold that row's offset, and FR-003's buffer
    has no loop to draw either.
  - Each is measured by M1's or M2's own measure and named with its figures, not judged: excepted from FR-003's closing test
    and from SC-002's measure. FR-003 closes or builds on the offset ponds and the drawn rows alone; a least pond or a row on
    the parcel's line neither closes FR-003 nor starts its build. The count is measured, not assumed.
- **PE2** (FR-006; the plan's exception PE2, ruled legitimate by `spec-fidelity` on the plan in round 1; plan decision D3): the
  column creeks opening on the drain trunk, and only those, are judged by their drawn end - the course end plus the round
  cap's half width - against the drain's centerline. Their course stops half a width short of the ring's middle line on
  purpose, so the cap reaches the line and no farther (the claim at `ditches`, `rust/phases/src/field/polder.rs`; 0019's
  drawing page, `#creek-mouth-on-ring-canal`: "Its end is drawn to the ring canal's middle line and no farther"). A mouth
  whose drawn end stops more than `0.1 ft` (GUESS, M3's tolerance) short is recorded by name with its figures and position
  and read by a `glyph-check` at 7x: a gap read is a defect, fixed in this work, deferred only where its fix is judged an
  overhaul and then with the measurement, the mechanism, the sketch and a named destination (plan M3); a gap no reader sees is not one, and the
  claim at `ditches` is restated to what is drawn (XIV). The creek mouths neither close nor build FR-006; the toes alone do.
- **E3** (FR-003; the drafter's reading of the 2026-12-01 re-measurement, the simpler reading, the drafter's choice and not
  the entry's; ruled legitimate by `spec-fidelity` in round 3, 2026-12-01, as narrowed here): a mulberry crown at a parcel's
  reflex corner, its nearest point of the parcel's line the corner and not a side, is judged by its distance from its own
  side's line, and stands outside FR-003's closing test, reported by name with its figures beside FR-003. Every such crown
  stands on its row's offset from its own side's line (R1, largest residual 0.000 ft); measured to the corner point the 17
  R1 names stand farther than their offset, never nearer. The ruling's grounds: FR-003 measures the bank and each row "along
  each side", so the side's line is the plain reading and the corner point the measurement's own; and these crowns stand on
  their offset and crowd nothing, so moving them would fix a difference, not a defect (the GM's definition of a defect,
  2026-11-19, as the ruling cites it).
  - **Not E3** (the same ruling, NOT LEGITIMATE): a side with no straight run (pond 12 side 1) is not excepted under E3 or
    any other name. Its corners' arcs meet at one point, a straight run of no length, and FR-003 measures it as written; its
    figure stands beside FR-003, 43.884 ft against the inset of 43.884 ft (observed 2026-12-01, method: T01's throwaway test,
    its meeting point's branch changed as `research.md` R1 records).

The first spec's E1 (an item in a parked stage neither built nor closed) is gone: the session confirmed the GM's 2026-11-21 ruling
holds those items (2026-12-01), and they are held (the Held section).

## Out of scope

- Resuming any parked stage (the GM, 2026-11-21).
- Every held item, until the GM's words lift it (the Held section).
- 355's hue taper (done by 355; the first spec's FR-013 saying so is dropped at the narrowing, the drafter's choice, as it named no
  live item).
- Any fix the entries do not sketch.

## Held: needs a parked stage (the GM 2026-11-21, docs/gm-rulings.md)

Moved here at the narrowing (2026-12-01): each item below needs a parked stage (the evidence and its search, item by item, under
Today's engine), and the
GM's ruling of 2026-11-21 ("Stop before homesteads, and talk first", quoted under Today's engine) holds every parked stage until
the GM and the session talk. Each keeps its entry word for word and has no requirement here; it is lifted only by the GM's
words.

### From this feature's own entry, as filed (2026-10-08)

- **The privy's sun-side share is under the ruled 0.727 on every scripted map** - re-measured 2026-10-07 (bearing 112.5-202.5
  from the nearest house): Inashiro 6 of 13, Kashikawa 4 of 17, Kuwabata 9 of 14, Mizuguchi 5 of 11, Sawada 7 of 17; the
  shortfall predates feature 280. Sketch: record the realized share in `meta` beside the target and walk the sector's
  bearings before its radii.
- **Sawada's entrance board stands inside the last junction** on the connector (re-measured 2026-10-07: the board 36 ft
  along it, a join at 50 ft; Inashiro, where the 280 review found it, is now clear): a household joins beyond it and passes
  within sight of the board, not by its face. Sketch: seat the entrance board at or beyond the outermost junction.
- **A bath room beside the main door is never drawn**: the work yard covers the front wall on every scripted house, so a hamlet
  whose seat is `main_door` (Kuwabata, Sawada) draws its bath rooms at the next seat, and `meta.bath_seats_drawn` says so
  (re-measured 2026-10-07: Kuwabata `floored_rooms` 2 and `stable_end` 3, Sawada `stable_end` 5, none at the door).
  Sketch: let the bath lap the yard's corner under the eaves beside the door - the yard's keep-out is a guess, the seat is not.
- **Some houses walk several times the straight distance to the way out** (the 280 round-5 review measured Mizuguchi's two east
  houses at about four times; re-measured 2026-10-07 on an approximate lane graph - ends within 8 px joined, each house tied
  to its nearest lane vertex - Mizuguchi's worst is now 1.46, Kuwabata's 3.69 (981 ft for 266) and Inashiro's 2.81 (550 for
  196)). Sketch: re-measure on the engine's own way graph first; if it holds, a detour test in `ways/sweeps.py` re-routes a
  way whose walk exceeds a ratio of its chord.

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

## History: the entry, as filed

Kept as the dike pond's history (2026-10-08); its paths and figures predate the Rust port, re-measured by FR-003's first step.
The entry's other four items are held (the Held section).


- **A dike pond's water is its parcel shrunk toward its center, not offset inward** (`landuse.py`, `s_w = 1 - DIKEPOND_WATER_INSET /
  apo`; `features.py` `_rounded_pond` the same): measured on Kuwabata's 29 ponds (settlement-review, 2026-09-29) the bank runs
  7-35 ft (p50 18.5) round a 23 ft average, thin on a long pond's sides and fat at its ends, and the four mulberry rows crowd the
  thin sides. Sketch: offset the parcel inward by the inset (a polygon buffer) for the water and each row loop, and re-measure
  the share.

## Carried: the other map-moving fixes from reviews

Carried word for word on 2026-10-10 (the GM, 2026-10-10: "Yes, please.", on the session's proposal to merge them); each old feature reads `Superseded by 358`. At specification (2026-12-01) each carried entry's filing lines (its Status, Affects and Input, and the line asking for a full spec) were dropped; its measurement and sketch stand as filed. At the narrowing (2026-12-01) 359, 360 and 362 moved to the Held section, word for word.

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

## Review history

- 2026-12-01, round 1: CHANGES REQUIRED, 2 items (live stages and the split's evidence; E2 bounded to rounding arcs), applied.
- 2026-12-01, round 2: FAITHFUL.
- 2026-12-01, round 1 (T02 and T04's pass): CHANGES REQUIRED, 1 item (E3's crowns in FR-003's exceptions), applied.
- 2026-12-01, round 2 (T02 and T04's pass): FAITHFUL on the rest, E3 sent to an exception check.
- 2026-12-01, round 3 (T02 and T04's pass, E3's exception check): (a) pond 12 side 1 without a figure NOT LEGITIMATE; (b)
  reflex-corner crowns from their side's line LEGITIMATE; applied (E3 narrowed to (b), the meeting point owed).
- 2026-12-01, round 4 (T02 and T04's pass): CHANGES REQUIRED, 2 items (measure the meeting point; R1's closing sentence), applied.
- 2026-12-01, round 5 (T02 and T04's pass): FAITHFUL.
