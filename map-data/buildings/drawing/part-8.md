# Drawing a building or compound plan - part 8 of 8

Part 8 of [drawing.md](../drawing.md), which lists every part (503 T65).

### Approaches and surroundings

<!-- Research: road to gate - CONVENTION: one flat earth-tone path running off the viewBox, no direction caption; research/questions/0088-highways-and-what-lines-them-kaido.drawing.html: period plans drew a road a flat color, the one period cross-line on a road (the Hagi road map of 1742) marking a slope, so no bands across a level road (449 T328) -->
<!-- Research: empty surroundings - CONVENTION -->
<!-- Research: sheet follows its map - CANON: the GM's ruling of 2026-09-20 (F257/request.md, `F257/request.md`, "The GM's request (verbatim, 2026-09-20)"), a sheet of a place a settlement map already draws follows the map -->
<!-- Research: subject sized from the record - research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.html: the record's bands, not the map glyph -->
<!-- Research: canopy glyph - CONVENTION: canopy-green circles on open ground only, touching at most -->
<!-- Research: road at the gate - research/questions/0088-highways-and-what-lines-them-kaido.drawing.html: the road the compound stands on at that road's width, the Imperial road 30 ft and a lesser highway 15-24 ft, with no wider ground before the gate; Ochiba's Imperial road passes its gate at 30 ft, Hayakawa's and Ubame's roads, read as lesser highways (a GUESS), pass theirs at 18 ft -->
<!-- Research: cart lane to a side gate - GUESS research/questions/0082-moving-goods-carts-packhorses-and-river-landings-kashi.drawing.html#wide-cart-lane: about 6 ft where carts use it; Ubame's and Hayakawa's cart lanes drawn 6 ft -->
<!-- Research: notice board size - research/questions/0190-notice-boards-kosatsuba.drawing.html: a roofed frame 16 x 6 ft, its long side to the road, on a stone footing 2 ft wider all round inside a fence; every gate board and Ubame's bounty board so drawn -->
<!-- Research: boundary pillars - GUESS research/questions/0083-clan-borders-and-their-markers.drawing.html#pillar-s-size-shaft: about 1 to 1.5 ft of shaft, up to about 3 ft with a plinth; Ubame's sheet draws each 3 ft square -->

- **Road to gate** - one flat translucent earth-tone path (no dashed overlay: its bands across the width read as a slope, steps or paving courses) across the sheet in front of the gate, running OFF the viewBox edge (`SHEET_FRAMED_TO_INK.road_runs_off`), at the width of the road the compound stands on (research/questions/0088-highways-and-what-lines-them-kaido.drawing.html: the Imperial road 30 ft, a lesser highway 15-24 ft; no wider ground before the gate); the road runs past the gate and the gate opens straight onto it, so no road ends at a gate wider than the gate itself (`GATEWAYS_KEPT_OPEN.road_no_wider`). It has no direction caption (`SHEET_LABELS_SAY_UNSEEN.no_always_true`).
- **The town outside the walls** - the parchment is left empty (`SHEET_FRAMED_TO_INK.surroundings_empty`), unless the surroundings are part of the subject.
- **A subject a settlement map already draws follows the map** (`SHEET_FOLLOWS_ITS_MAP`): it declares the map in its notes - `**On map**: <manifest path> - <manifest key> at (<x>, <y>) = <sheet id>` - and shows there what the map shows and nothing the map does not. Its size is the record's, and the map is edited to the sheet. The notes say which of the program's items the map overrode, and why. Checked in both directions by `matches_map` (`rust/building_maps/src/audit/mapmatch.rs`, the classes in `F257/contracts/on-map.md`); the frame is cropped to the ink like any other sheet's, and `matches_map` holds every map feature inside that frame. A program item that a map can record is declared a SITE item (`site` in `types.json`) and is asked for only where the declared map shows its class inside the frame.
- **Trees** - a canopy is a circle in the canopy green `#7A8C5C` (its own fill or its group's, or any circle in a `<g id="trees">`), and it stands on open ground (`TREES_ON_OPEN_GROUND`; checked by `trees_overlap`).

## Composition: perimeter buildings + a named court-spine

<!-- Research: office front, residence rear - research/questions/0090-magistrates-compounds-jinya-and-yamen.drawing.html: outer office court, inner residence court behind a divider - the yamen's order, and in a Japanese compound Takayama's, whose residence stood at the back of the office (one case) -->
<!-- Research: buildings ring the edges - research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: court centers held open, ~60% open -->
<!-- Research: named court spine - research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: forecourt, hearing court (oshirasu), garden and the ground between the courts stay open -->
<!-- Research: perimeter-first placement order - GUESS: no source could speak to it, a value of ours (feature 417 T36 pass P4, 2026-10-25); N/S rows own the corners, then E/W, then the divider hall -->
<!-- Research: second rank - research/questions/0115-servants-in-a-samurai-household-where-they-sleep-and-how-they-were-hired-hokonin.drawing.html, research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html: the rear rank holds stores (the Higuchi house's storehouse behind the main house); servants lodge on the street edge, never in a rear rank -->
<!-- Research: coverage band - research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: ~30-42% -->
<!-- Research: few large masses - research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: rooms gathered into a few connected buildings -->

A compound is composed courts and not buildings scattered inside walls (`SHEET_BUILDINGS_RING_COURTS`); a jin'ya is about 60% open.

- **Office in front, residence behind.** The compound splits into an outer court, public and administrative, at the gate, and an inner private one behind the divider - the Chinese yamen's order ("front yamen, rear residence"), drawn for every plan; in Japan it rests on one case, Takayama, where the intendant's residence stood at the back of the office (research/questions/0090-magistrates-compounds-jinya-and-yamen.drawing.html).
- **Buildings at the edges.** Service and storage buildings stand along the outer court's walls; the office hall backs the divider, its dais overlooking the hearing court; the residence backs the inner court's north wall or the divider; kitchen, shrine and retainer housing stand along the inner walls. `make pack-audit` counts the divider as a wall.
- **The open ground is named courts:** the **forecourt** (the apron just inside the main gate), the **hearing court** (roofed, before the office hall's dais), then past the divider the **inner garden or court**. Open ground against a wall, between two buildings, is the slack to tighten.
- **The order of seating:** the courts are reserved first; then the north and south rows, which own the corners; then the east and west columns, which flow below them; then the hall on the divider, centered between the columns. Each building slides along its wall past what is there, with its fire gap. Within a row the highest `order`, then the largest, goes first.
- **Second rank:** a storehouse, and nothing else, may stand behind the row at the wall (`rank=2`; `SHEET_BUILDINGS_RING_COURTS.stores_alone_behind`), as the Higuchi house kept one beyond the ground behind the main house.
- **The generator ([`rust/building_maps/src/compound/`](../../../rust/building_maps/src/compound.rs))** encodes this as a FEET-FIRST program + perimeter-first placement: a spec file beside the sheet (`<map>.compound.json`) declares the envelope, the reserved court-spine, the gates and the buildings sized IN FEET with a wall tag (`court` + `wall`, plus `order`/`rank`, an `inset`, an ell `joins`, rooms, bays and doors), and `l7r-building-maps compound <spec>` (`make compound SPEC=...`, or `make map`) composes and draws the sheet: the spine and the gates' approaches filed first in a grid, each building by one span search along its wall's band from its row's first long-enough gap, the parts by their rules against their anchors, the open ground swept for an unnamed central void and the cart route, the captions declared and placed by the one placer. A building with no room on its wall refuses the program (`ROOM_GIVEN_BEFORE_PACKING`): move the envelope or the program's knob, never squeeze. Footage is the source unit; pixels are derived (3 px/ft) only at the write. Use it to START a new compound with the composition already right, then hand-refine into the final pool SVG (the particulars, relics, and annotations are added by hand). Building masses in the program are sized to the ~30-42% coverage band (real jin'ya consolidate into a few large masses). Two worked examples: `pool/magistracies/county-magistracy-example/` (a generic magistracy, its program built from the county program and its knobs: 30% coverage, garden/hearing-court/forecourt spine held open) and `pool/magistracies/ochiba-roundtrip-test/` (the **round-trip test** - the hand-authored Ochiba re-encoded as a program and re-placed: the residence owning the N corner, the kitchen its ell, the office hall centered behind the oshirasu, the servants in the street range as the hand sheet lodges them).

## Compound programs

<!-- Research: catalog pointer - NONE -->

A type of building with a program of its own has it in [`programs/`](../programs/), one file a type ([`CLAUDE.md`](../CLAUDE.md) lists them); what every sheet of the type must hold is declared once, in [`types.json`](../types.json) (`BUILDING_TYPE_DECLARED_ONCE`). An item names its kind, and its class and reason are that kind's entry in the registry ([`kinds.rs`](../../../rust/gate/crates/registry/src/kinds.rs)'s `SHEET`, its write-up under [`assets/modals/sheet/`](../../interactive/assets/modals/sheet/)).

## Adding a building type

<!-- Research: type workflow - NONE -->

The steps are in [`new-type.md`](../new-type.md).

## Checklist for a new diagram

<!-- Research: labels and title block - CONVENTION: no always-true labels, no summary line, no legend, compass or staffing box -->
<!-- Research: crop and scale bar - CONVENTION -->
<!-- Research: guest and service doors - research/questions/0104-the-formal-entrance-and-a-guests-arrival-genkan.html: guest entrances feed a court or garden -->
<!-- Research: size hierarchy - research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: office hall, residence, rowhouse; the residence the largest domestic building, kitchen, bath and shrine hall below it; stable below the barracks; small storehouses below the rowhouse, the order only (the fraction a DEVIATION); the grain storehouse by the rice held -->
<!-- Research: cell below the barracks - GUESS: no page sizes a jail cell against the guards' quarters --><!-- Research: packing coverage - research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: ~30-42%, fire gaps ~6-8 ft, kura ~6-10 ft, apron ~15-20 ft -->
<!-- Research: clear gateways - GUESS: no source could speak to it, a value of ours (feature 417 T36 pass P4, 2026-10-25); nothing stands in a passage -->
<!-- Research: gate hierarchy - research/questions/0093-the-main-gate-and-its-gatekeepers-nagaya-mon.html: the Joge drawing of 1869 labels a main gate and a small gate side by side; the lesser gate's width is a GUESS -->
<!-- Research: structures clear of wall ink - research/questions/0092-compound-walls-neribei-and-tsuijibei.drawing.html -->
<!-- Research: maids' room - GUESS research/questions/0115-servants-in-a-samurai-household-where-they-sleep-and-how-they-were-hired-hokonin.drawing.html#large-household-s-maids: the checklist's maids' room under the main roof at the kitchen end, as the Aizu chief retainer's house kept the rooms of its maids and servants in the house; that the maids slept there a GUESS -->
<!-- Research: privies and rear strip - research/questions/0101-privies-setchin.drawing.html: the house's two privies built into it (the family's place a GUESS), ~3-4 a compound (a GUESS); the rear strip filled or narrowed to an alley, both a GUESS on research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html -->
<!-- Research: fire-water tubs - research/questions/0100-fire-and-the-fireproof-storehouses-dozo.drawing.html: ~8-12, kitchen 2, none at the kura -->
<!-- Research: practice ground sizing - GUESS research/questions/0165-martial-training-grounds-and-dojo.drawing.html#size-about-90-135: ~90-135 sq ft per drilling samurai -->
<!-- Research: practice ground beside the watch, no dojo - research/questions/0165-martial-training-grounds-and-dojo.drawing.html: an open practice ground in the compound beside the guards' quarters, no hall at a county magistracy -->

The questions are in [`checklist.md`](../checklist.md). The claims they rest on stay here, where the claims tools read them.

<!-- Research: checklist house size - research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html, research/questions/0118-samurai-house-lots-and-houses-by-rank-bukeyashiki.drawing.html: the magistrate's house about 49 tsubo with its kitchen, bath and corridor (research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html: the 150-koku district magistrate's house the plan is measured against), up to about 2,400 sq ft (~67 tsubo) for a richer posting (research/questions/0118-samurai-house-lots-and-houses-by-rank-bukeyashiki.drawing.html: a senior lot's house covers about 1,200 to 2,400 sq ft; that a rich posting's magistrate keeps a senior house is a GUESS, recorded on research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html); a larger house a DEVIATION with its reason -->
<!-- Research: checklist tub seat - research/questions/0100-fire-and-the-fireproof-storehouses-dozo.drawing.html: each fire-water tub outside its building, beside a door of it (the ~2 px clearance a drawing convention) -->
<!-- Research: an entrance on every lodging - GUESS: no source could speak to it, a value of ours (feature 417 T36 pass P4, 2026-10-25); each lodging block drawn with its own entrance so the plan shows how it is entered -->
