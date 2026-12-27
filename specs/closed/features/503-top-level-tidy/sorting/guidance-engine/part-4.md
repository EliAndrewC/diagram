# The engine guidance, sorted: part 4 of 6

Part of [guidance-engine.md](../guidance-engine.md), which says how a row is read. Here: `placement.md`, `placement/part-1.md`, `placement/part-2.md`, `placement/part-3.md`, `rust-code.md`.

## `docs/guidance/engine/placement.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-13 | Title and the list of parts | dead | - |  |

## `docs/guidance/engine/placement/part-1.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-4 | Title and pointer | dead | - |  |
| 5-11 | What a feature gets wrong is mostly order | decision, new | `PLACEMENT_STAGE_ORDER` | **mode**: line 7 |
| 13-24 | The Python engine's three registries and the trap between them | dead | - |  |
| 26-31 | The frozen page that shows the hamlet stage by stage | reference | `rust/phases/CLAUDE.md`, one line | the reference the Rust port is judged against |
| 33-36 | The driver's list of stages is the authority on order | decision, new | `PLACEMENT_STAGE_ORDER` | the list is `rust/phases/src/driver.rs` now |
| 38-44 | The table of 23 stages: its head and rows 1 to 5, water frame, field, sink, seat, waterward | reference | `rust/phases/CLAUDE.md`, beside its row for `driver.rs` | these five are live |
| 45-47 | Rows 6 to 8: homesteads, track, appurtenances | reference | `rust/parked/CLAUDE.md` | parked |
| 48-62 | Rows 9 to 23: the stages after the appurtenances | reference | `rust/parked/CLAUDE.md` | in neither crate: said there to be the Python engine's, not yet drawn in Rust |
| 64-69 | Houses come first because that is how lanes were trodden; a paved road is the exception | decision, new | `PLACEMENT_STAGE_ORDER` |  |
| 71-73 | A lane laid before the houses keeps them off its ground | decision, new | `PLACEMENT_STAGE_ORDER` |  |
| 75-86 | Must not be drawn on a thing: after it. Fills ground: after. Reserves ground: before | decision, new | `PLACEMENT_STAGE_ORDER` |  |
| 88-92 | A change of order is settled on paper first, and a moved stage is named in the commit | decision, new | `PLACEMENT_STAGE_ORDER` |  |
| 94-97 | Three ways a placer and a check disagree | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |
| 99-110 | The first two ways, center tests and circles | dead | - | `_fits` and `block_polys` are gone |
| 111-116 | The placer tests the size, place and turn it will draw | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |
| 118-121 | A point test suits a scatter, never a thing with an extent | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |

## `docs/guidance/engine/placement/part-2.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-4 | Title and pointer | dead | - |  |
| 5-18 | Four families of distance rule and what each may measure from | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` | its examples are the Python battery's |
| 20-25 | What the three wrong conventions cost | reference | `GAPS_MEASURED_FROM_FOOTPRINTS`, its reasons |  |
| 27-32 | A gap rule has a test at the offset where the conventions disagree | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` | the test it names is gone |
| 34-43 | The sweep of the Python checks | dead | - |  |
| 45-48 | One helper measures an exact gap | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |
| 50-57 | No average stands in for the thing a verdict is about | decision, new | `GAPS_MEASURED_FROM_FOOTPRINTS` |  |
| 59 | A known debt of `_fits` | dead | - |  |
| 61-69 | A new glyph declares its kind for the page | decision, new | `DRAWN_INK_HAS_A_KIND` (one with T30's) |  |
| 71-83 | A new feature is entered in one registry, which decides every pair | decision, new | `KIND_DECLARES_ITS_OVERLAPS` |  |
| 85-87 | No rule keeps its own list of what to stay clear of | decision, new | `KIND_DECLARES_ITS_OVERLAPS` |  |
| 89-95 | The registry refuses at the moment a thing is recorded; one permission covers every feature | decision, new | `KIND_DECLARES_ITS_OVERLAPS` |  |
| 97-106 | The same holds for captions | decision, new | `KIND_DECLARES_ITS_OVERLAPS` |  |
| 108-117 | A thing is recorded with a footprint the registry can read | decision, new | `KIND_DECLARES_ITS_OVERLAPS` |  |
| 119-127 | A probe reads every list of things and measures the box the check measures | decision, new | `DIAGNOSTIC_OBSERVES_NEVER_RESTATES` |  |
| 128-130 | A probe that gives up says so | decision, new | `DIAGNOSTIC_OBSERVES_NEVER_RESTATES` |  |
| 132-136 | A caption seated at the end cannot be reserved by reading it back | dead | - | `place_caption` and `finish()` are gone |
| 138-141 | The checklist for a new feature | decision, new | `KIND_DECLARES_ITS_OVERLAPS` |  |
| 143-146 | What `open_seat` tests against the bound | dead | - | the function is gone |
| 148-157 | A correction that never converges: one placer took items off its list, another walked it | reference | `docs/process/when-a-fix-fails.md` |  |
| 159-166 | The rule that randomness must not ripple | dead | - | the GM retired it (feature 219) |
| 168-184 | How a draw is made: from the place, or from a named scope | reference | `rust/phases/src/pyrand.rs`, its header |  |
| 186-188 | Convert every draw site at once | dead | - | the conversion is over |

## `docs/guidance/engine/placement/part-3.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-4 | Title and pointer | dead | - |  |
| 5-15 | Routing a way: fixed bends fail; scale the bend to the run | reference | `rust/parked/CLAUDE.md` |  |
| 17-30 | The lattice router's two rules, and the lattice proposes while the real shapes decide | reference | `rust/parked/CLAUDE.md` |  |
| 32-35 | Prefilter the clearance test by bounds | decision, new | `OVERLAP_SCAN_INDEXED_ONCE` |  |
| 37-42 | Placed right, never repaired: one predicate, asked before placing | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 42-43 | Where nothing fits, more room; never a relaxed rule, a dropped feature or a refused map | decision, new | `ROOM_BEFORE_PACKING` (T32's) |  |
| 43-48 | A rule coded in two places is a defect; the GM's words on place then check | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 50-52 | Why no check holds it | reference | `MAP_RULE_KEPT_BY_ITS_PLACER`, its reasons |  |
| 54-62 | Two stages that ran in the wrong order | reference | `PLACEMENT_STAGE_ORDER`, its reasons |  |
| 64-68 | A stage reserves ground, before the houses, or fills it, after them | decision, new | `PLACEMENT_STAGE_ORDER` |  |
| 70-74 | There is no third kind that repairs | decision, new | `MAP_RULE_KEPT_BY_ITS_PLACER` |  |
| 76-78 | Why a wrong order is silent | reference | `PLACEMENT_STAGE_ORDER`, its reasons |  |

## `docs/guidance/engine/rust-code.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-10 | Title, and what the checks already refuse | reference | `docs/process/rust-code.md` |  |
| 12-15 | One lint tool and one formatter | decision, new | `RUST_LINTED_BY_ONE_TOOL` |  |
| 16-17 | An exception is `expect` with its reason, not `allow` | decision, new | `RUST_LINTED_BY_ONE_TOOL` |  |
| 19-25 | A function is at most 100 lines, and why 100 | decision, new | `RUST_FUNCTION_LINE_CAP` |  |
| 26-28 | The cap is no call for small functions | decision, new | `RUST_FUNCTION_LINE_CAP` |  |
| 29-33 | A function refused as too long is split by its steps, not trimmed | decision, new | `RUST_FUNCTION_LINE_CAP` |  |
| 35-40 | Tests with the code; a test's name says the behavior | reference | `docs/process/rust-code.md` |  |
| 41 | One test over a table of inputs | reference | `docs/process/rust-code.md` |  |
| 42-44 | Code at an outside service is tested on saved responses | decision, new | `OUTSIDE_SERVICE_TESTED_ON_RESPONSES` |  |
| 45-46 | A boundary that cannot be reached states its exclusion | decision, joins | `COVERAGE_FLOOR_FULL.nothing_marked_out` |  |
| 47-48 | No list of tests, or of tests to skip | decision, joins | `COVERAGE_FLOOR_FULL.every_crate_owes` |  |
| 50-54 | No machine's path in the code | decision, new | `NO_MACHINE_PATH_IN_CODE` |  |
| 56-70 | A list that repeats the code is derived from it | decision, joins | `FILE_LINE_CAP` | waits |
