# Feature 346: lighting a watercourse paints over the things that cross it

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-12-01 (filed 2026-10-08)

**Status**: Superseded by the standalone task S1592 (2026-12-25, S1566; the GM, 2026-12-25: "The thing about standalone tasks covers those 12 older features as well"). Was: Open - specified 2026-12-01 (the orchestration shakedown, with 358)

**Affects**: hamlet, interactive page

**Approved**: the GM, 2026-12-01, "let's do both the two features you suggested, the small one and the slightly larger one. But let's wait until this current feature is completely closed out" (and "we can work both features at once as a test of the orchestration")

**Request**: [`request.md`](request.md) - the GM's words verbatim.

**Predecessors**: features 200, 201 and 203 (raster mode: the page below the raster scale is one image of the whole picture, and the lit class is redrawn as vector above it; 201's wash for lit fills); feature 228 (the crop dike lights as a ring); feature 230 (whose review measured this); feature 231 (`make page-lit`); spec 134 FR-010 (the HTML target does not change the SVG or the PNG); features 444 and 449 (the engine is now Rust).

**History**: filed 2026-10-08 by feature 330 from `future-work/cross-cutting.md`, "Lighting a watercourse paints over the things that CROSS it (measured 2026-09-12, feature 230)", when the GM retired that directory: *"Everything that is there should instead become an unimplemented spec kit feature."* The entry as it stood is kept below under "The filed entry (2026-09-12 measurements, history)". The GM's words for THIS spec are the approval line above and nothing else: every requirement below is the filed entry's or the drafter's, and a choice the drafter made is named as one.

## Summary

On the sheet, a footbridge's deck and a washing place are drawn OVER the water they cross; that is how a reader knows they are a crossing at all. On the interactive page in raster mode, hovering the water lights it and puts the water back on top of them. Feature 230's review measured it on Inashiro's page on 2026-09-12 (the figures are below, as history). This spec's round-1 `spec-fidelity` review measured today's page (observed 2026-12-01, method: `make page-lit MAP=pool/hamlets/inashiro/inashiro.html CLASS=...`, raster mode, the tool's opening view at 1.39x of fit): lighting the irrigation ditch repaints 42.4% of the footbridge's pixels on screen (117/276), 20.0% of the washing place's (6/30) and 1.0% of the drainage ditch's; lighting the stream or the drainage ditch repaints nothing that crosses them; Inashiro's one weir (`inashiro.json` `weirs`, `"form": "fence"`) has no pixels of its own on screen in that view. Those figures are the reviewer's, not FR-001's record, which is still owed. This feature re-measures the defect on today's engine first, and then, if it still stands, keeps whatever crosses a lit watercourse drawn above it on the page, as the sheet draws it, without changing the sheet.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - the defect is re-measured on today's engine (Priority: P1)

The filed figures predate the Rust port (features 444, 449). Before anything is built, the reviewer lights each watercourse on Inashiro's page with `make page-lit` and records what share of each crossing's on-screen pixels the lit water repaints today - the footbridge's and the washing place's, and any other class the report shows repainted.

**Why this priority**: every later requirement rests on the defect still standing; the port may have changed the page's structure, and the fix is priced against the measured numbers, not the filed ones.

**Independent Test**: run the three FR-001 invocations (the irrigation ditch, the stream, the drainage ditch) on the current `pool/hamlets/inashiro/inashiro.html`; the report lists, for each lit watercourse class, the share of each repainted class's on-screen pixels that change.

**Acceptance Scenarios**:

1. **Given** Inashiro's page as the engine writes it today, **When** the irrigation ditch is lit in raster mode, **Then** `make page-lit` reports the footbridge's and the washing place's changed-pixel shares, and they are recorded in this feature's record with the date.
2. **Given** the same page, **When** the stream is lit, **Then** the share of every class the report shows repainted where it crosses the stream is recorded likewise. The round-1 review found none: on today's page this run discriminates nothing, and its record says so.
3. **Given** the same page, **When** the drainage ditch is lit, **Then** the share of every class the report shows repainted where it crosses the ditch is recorded likewise.

---

### User Story 2 - what crosses the water stays on top when the water is lit (Priority: P1)

A reader on the interactive page, below the raster scale, hovers a stream or a ditch. The water lights; the footbridge's deck and the washing place that cross it stay drawn above the lit water, in their own colors, as on the sheet.

**Why this priority**: this is the defect; a crossing the reader cannot see over the lit water no longer reads as a crossing.

**Independent Test**: after the fix, the FR-001 invocations report every class repainted where it crosses the lit water at or under the SC-002 bound; a lit screenshot (`make page-lit ... OUT=`) shows the footbridge and the washing place above the lit stroke.

**Acceptance Scenarios**:

1. **Given** Inashiro's page in raster mode, **When** the irrigation ditch is lit, **Then** the footbridge's deck and the washing place where they cross the ditch are drawn above the lit stroke.
2. **Given** the same page, **When** the stream is lit, **Then** whatever crosses the stream is drawn above the lit stroke. On today's page lighting the stream repaints nothing in the measured view (the round-1 review's measurement), so this scenario holds before the fix as well as after it and is no evidence that the fix works.
3. **Given** the page zoomed past the raster switch (vector mode, `make page-lit ... VECTOR=1`), **When** either watercourse is lit, **Then** the crossings are drawn as they were before this feature (the vector page already carries the draw order; this feature does not change it).

---

### User Story 3 - the hover stays fast (Priority: P2)

Lighting a watercourse costs about what it costs today; the fix does not bring back the whole-class restacking feature 201 priced and declined.

**Why this priority**: feature 201 declined exact stacking for its cost (R2); a fix that brings that cost back is the same declined trade.

**Independent Test**: the hover cost of lighting each watercourse on Inashiro's page, measured before and after the change (FR-003), stays within the SC-003 bound.

**Acceptance Scenarios**:

1. **Given** the hover cost measured before the change, **When** the change is built, **Then** the hover cost of lighting the irrigation ditch and the stream is measured again and the two figures are recorded side by side.

---

### Edge Cases

- **The re-measure finds no defect.** If FR-001 finds every share already at or under the SC-002 bound on today's engine, the feature closes with that measurement recorded and builds nothing (FR-001's exception, for `spec-fidelity` to rule on). A share counts as evidence that the defect is gone only when that crossing's class has pixels on screen in the measured view; a class with no pixels on screen settles nothing.
- **The weir is not a measured crossing** (a choice). Inashiro's one weir, a fence form, has no pixels that `make page-lit` credits to it in its view (the round-1 review's measurement). The tool lights at the page's opening view and takes no zoom argument, and its one other view, `VECTOR=1`, is past the raster switch, where FR-006 changes nothing; so no share can be measured for the weir. A lit `OUT=` screenshot judged by eye is not adopted either: the drafter took the simpler of the reviewer's two routes. The weir is held to FR-002 by that requirement's general rule, and it is dropped as a measured criterion of SC-002.
- **A crossing over a watercourse the entry did not measure.** Inashiro also carries a drainage ditch; FR-001 measures it too, and whatever crosses it is held to FR-002 like the other two (a choice: one more run, and the behavior is a property of lighting any watercourse, not of two classes).
- **A thing drawn after the water that is not a crossing** (a label, a tree crown overhanging a bank). FR-002 keeps above the lit water whatever the sheet draws above it where it overlaps; it does not single out crossings by kind. This is the filed sketch's shape (carry the order) and the simpler rule than a list of crossing classes (a choice).
- **Two crossings over the same stretch** (a footbridge beside a weir): they keep their own order relative to each other, the sheet's.
- **A lit FILLED class** (a paddy) is out of scope: feature 201's wash still answers it, unchanged (see FR-004).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001 (re-measure first)**: before any change is built, the defect MUST be re-measured on today's engine on Inashiro's page in raster mode, one run per watercourse class:
  `make page-lit MAP=pool/hamlets/inashiro/inashiro.html CLASS="irrigation ditch"`,
  `make page-lit MAP=pool/hamlets/inashiro/inashiro.html CLASS="stream"` and
  `make page-lit MAP=pool/hamlets/inashiro/inashiro.html CLASS="drainage ditch"`,
  recording, with the date, the changed-pixel share of every class the report shows repainted where it crosses the lit water (the footbridge's and the washing place's, in the round-1 review's measurement), and naming each crossing class that has no pixels on screen in the view (the weir, in that measurement). These figures, not the filed 2026-09-12 ones, are what SC-001 and SC-002 compare against. EXCEPTION, named for `spec-fidelity` to rule on: if every share is already at or under the SC-002 bound, the feature records the measurement and closes without building FR-002 to FR-004. A share counts as evidence that the defect is gone only when that crossing's class has pixels on screen in the measured view; a class with no pixels on screen settles nothing.
- **FR-002 (the crossings stay on top)**: in raster mode, while a watercourse class (the stream, the irrigation ditch, the drainage ditch, and any other stroked water class the page lights) is lit, every part of the picture that the sheet draws AFTER that watercourse and that overlaps it MUST be drawn above the lit stroke, in the sheet's order and in its own unlit colors - as the sheet and the vector page draw it.
- **FR-003 (price before building)**: before FR-002 is built, its cost per hover MUST be measured on Inashiro's page for lighting each watercourse, against the hover cost of the page as it ships today (feature 201's R2 table is the method: milliseconds per hover action in the browser, measured by hand while the feature is worked - page speed is never a gated test, the GM's 2026-09-07 ruling recorded in spec 201). The filed entry's candidate - carry the ORDER, not the geometry: at page-write time record per lit class which later leaves overlap it, and in raster mode draw those few leaves above the lit group in their own order - is the first candidate to price; the entry's reason to think feature 201's 223 ms (recorded in feature 201's research.md (R2, R3), method: the `hyb3` prototype timed in Chrome) does not transfer (the redraw is bounded by the overlap, a handful of elements per hover, not a whole class) is the thing that measurement tests. Which mechanism ships is the plan's, held to SC-003.
- **FR-004 (filled classes unchanged)**: lighting a FILLED class keeps feature 201's 0.45 wash as it ships; this feature does not change it (a choice of scope: the filed defect is a stroke's, and the wash, which does nothing for a stroke, answers the fill).
- **FR-005 (the sheet is not changed)**: the fix MUST be on the page alone; the SVG and the PNG MUST draw what they drew before (spec 134 FR-010, carried forward). Splitting the water stroke geometrically where a fixture crosses it stays REFUSED, because it changes the SVG and the PNG.
- **FR-006 (vector mode unchanged)**: above the raster switch the page already draws the true order; its lit behavior MUST NOT change.

### Key Entities

- **A watercourse class**: a stroked water class the page lights as one (the stream, the irrigation ditch, the drainage ditch on Inashiro). Its stroke is opaque by design so a ditch reads as a ditch.
- **A crossing**: whatever the sheet draws after a watercourse and over it - on Inashiro, measured, the footbridge's deck and the washing place over the irrigation ditch; the weir, a fence form, has no pixels on screen in the measured view (see Edge Cases).
- **The raster image and the lit redraw**: below the raster scale the page is one image of the whole picture with every leaf outside the lit class hidden and the lit class redrawn as vector above the image (features 200, 201, 203). The image carries the sheet's draw order; the redraw, as filed, carries none of it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001** (FR-001): the FR-001 shares are recorded in this feature's record, dated, before the first change to the page is committed.
- **SC-002** (FR-002): after the change, for each lit watercourse class, every class that the FR-001 report shows repainted where it crosses the lit water is at or under `2%` in `make page-lit` on Inashiro's page. A class with no pixels on screen in the measured view (the weir, today) is not judged by this criterion (see Edge Cases). The `2%` is a knob, GUESS: room for the antialiased rim where the lit stroke meets the crossing's edge, not a measured figure; the reviewer may set it from the first post-fix measurement.
- **SC-003** (FR-003; a hand measurement, recorded in this feature's record, never a gated test - the GM's 2026-09-07 ruling recorded in spec 201): the hover cost of lighting each watercourse on Inashiro's page grows by no more than `20 ms` over today's measured cost, and a wheel turn with nothing lit grows by no more than `5 ms`. Both numbers are knobs, GUESS: set well under feature 201's declined 223 ms per hover and its 16 -> 168 ms wheel turn (recorded in feature 201's research.md (R2, R3), method: the `hyb3` prototype timed in Chrome, `F201/research.md` R2); to be replaced by the FR-003 measurement's own figures.
- **SC-004** (FR-005): `make picture-diff` of Inashiro's PNG and SVG before and after the change reports no differing share attributable to this feature (the change touches the page alone).
- **SC-005** (FR-004, FR-006): lighting the paddy in raster mode, and lighting either watercourse past the raster switch (`VECTOR=1`), report the same `make page-lit` shares before and after the change, within the SC-002 knob.
- **SC-006**: a `settlement-review` pass of Inashiro's page and the gate green.

## Decisions Recorded *(mandatory for any feature that changes what a map draws or states)*

| Decision | Class (accurate / deviation / guess) | Why | Recorded at |
|---|---|---|---|
| A crossing stays drawn above a lit watercourse on the page | accurate - to the sheet: the page shows the order the SVG and PNG already draw | page behavior, not a question about how a place was built: no research question (`research-pass` not owed; root CLAUDE.md, the research rules) | this spec, FR-002; the page code that carries the order, at build |
| Lit filled classes keep the 0.45 wash | accurate - unchanged from feature 201 | out of this feature's scope | `F201/research.md` R4 |

## Assumptions

- Inashiro's page is the measuring page because the filed figures were taken there and the lit irrigation ditch still repaints its footbridge and its washing place (the round-1 review's measurement); other pool maps take the same code and are checked by the gate, not re-measured one by one (a choice).
- `make page-lit` is the measurement today: feature 449 T150 ported it to Rust (`rust/mode_a/src/diagnostics/page_lit.rs`) and deleted the Python, with its arguments unchanged.
- The class keys `stream`, `irrigation ditch` and `drainage ditch` are Inashiro's watercourse classes as its manifest names them on 2026-12-01; FR-001's runs confirm them. Its delivery ditch and field channel have glossary entries but no pixels on screen in the measured view (the round-1 review's measurement), so FR-001 does not run them (a choice); FR-002 holds them by its general wording.

## The filed entry (2026-09-12 measurements, history)

This is the entry as filed (feature 330, 2026-10-08) and measured by feature 230's fifth settlement-review pass on 2026-09-12, before the Rust port. Its figures and its file paths are superseded by FR-001's re-measure; they are kept as the record of why the feature exists and what was already priced.

- **Measured, 2026-09-12** (`make page-lit` on Inashiro's page): lighting the irrigation ditch repainted 35.8% of the footbridge's ink and 29.5% of the weir's; lighting the stream repainted 57.7% of the weir's.
- **Mechanism, as recorded then**: the raster image carries the map's true draw order; the vector redraw of the lit class carries none of it, so a lit stroke lands over everything the image drew after it. Not new with feature 230 - any footbridge over a stream has behaved this way since raster mode shipped - but the weir was a new thing standing in the water and the worst case measured.
- **Priced and declined once already** (feature 201, for FILLED shapes: a lit paddy hiding its own bunds and beans): exact stacking cost 223 ms per hover on the paddy against 40 ms shipped (recorded in feature 201's research.md (R2, R3), method: the `hyb3` prototype timed in Chrome), and a wheel turn with nothing lit went from 16 to 168 ms (`F201/research.md` R2); a mask cost, in the entry's words, "300-1,100 ms", which R3 gives as 300-800 ms per hover and a wheel turn with nothing lit going from 17 to 1,099 ms. Feature 201 shipped the 0.45 wash instead (R4). The wash does nothing for a STROKE, which is opaque by design.
- **The sketch**: the shape feature 228 took for the crop dike one level down - carry the ORDER, not the geometry. Record per class which later leaves overlap it at page-write time (the page writer of the time already computed that overlap to decide its merge buckets; whether today's Rust page writer does is for the plan to establish), and in raster mode draw those few leaves above the lit group in their own order. Bounded by the overlap: a handful of elements per hover, not feature 201's whole-class restacking. Carried forward as FR-003's first candidate.
- **Refused**: splitting the water stroke geometrically where a fixture crosses it - cheaper on the page, but it changes the SVG and the PNG, which spec 134 FR-010 forbids. Carried forward as FR-005.

## Review history

- 2026-12-01, round 1: CHANGES REQUIRED, 3 items (weir premise restated to today; SC-002 covers every repainted class; exception counts only on-screen shares), applied.
- 2026-12-01, round 2: FAITHFUL.
