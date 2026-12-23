# The building programs sorted

Load this file when: you need the line for a passage of `docs/guidance/maps/building-programs.md` or one of its eight parts.
[`guidance-programs.md`](../guidance-programs.md) says how to read a line and answers the three questions for each letter. A decision given
by its name and no letter is answered in the list of T30 (`guidance-buildings.md`) or T32 (`guidance-research.md`).

New places, all beside `types.json`, the declaration they describe:

- **MANOR**: `l7r/diagram/buildings/programs/county-magistracy.md`, in parts past the size bar
- **SHRINE**: `l7r/diagram/buildings/programs/country-shrine.md`, the same
- **INDEX**: `l7r/diagram/buildings/CLAUDE.md`, which does not exist today

After T57 the folder is `map-data/buildings/`. Each claim (a `<!-- Research: ... -->` line) moves in the same section as the prose it
supports, since the claims tools key it by section.

## `building-programs.md` (20 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-3 | title; where the scale and vocabulary live | reference | INDEX. `MODE` |
| 4-7 | when to load it: a compound whose type has a program; a type without one gets it before its exemplar lands | reference | INDEX. The second half is step 3 of "Adding a building type" (`buildings/part-8.md`, T30's) |
| 8-20 | the list of parts | dead | the new files list their own |

## `building-programs/part-1.md` (50 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-7 | what a program is; where its research is; the types planned next | reference | INDEX |
| 8-9 | a type is declared once, and the table is written from the declaration | decision I | the decision; one line in INDEX says to edit `types.json` and never the table |
| 10-11 | heading "Magistrate's manor (county magistracy)" | reference | MANOR, its words unchanged |
| 12-18 | 5 claims: walls and gates, the postern, the service gate, prisoners, wall display | reference | MANOR |
| 19-28 | 10 claims: guest doors, the border court, the outer court's buildings, the granary and its cart gate, the two courts, the divider's gate | reference | MANOR |
| 29-36 | 8 claims: the office hall's rooms, clerks and size bands | reference | MANOR |
| 37-38 | 2 claims: the residence's doors, the rear strip | reference | MANOR |
| 39-41 | 3 claims: the compound's shrine and its tree | reference | MANOR |
| 42-48 | 7 claims: wells, their gear and roofs | reference | MANOR |
| 49-50 | 2 claims: the hearing court's floor, privies by zone | reference | MANOR |

## `building-programs/part-2.md` (42 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-8 | 4 claims: privies | reference | MANOR |
| 9-12 | 4 claims: fire-water tubs, the notice board, the practice ground | reference | MANOR |
| 13-17 | 5 claims: the residence's size, the walls moved in, open ground, staffing, the kitchen garden | reference | MANOR |
| 18-22 | 5 claims: the knobs of tier, posting wealth and granary | reference | MANOR |
| 23-26 | 4 claims: the armory's site, share and size, and the study's seat | reference | MANOR |
| 27-32 | 6 claims: the knobs of staff housing, tenure and particulars; an upland granary | reference | MANOR |
| 33-42 | 9 claims: the cart route, visitors, the alley, the gate's furniture, the guest house, the dais and the clerks | reference | MANOR |

## `building-programs/part-3.md` (22 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-5 | the part's header | dead | - |
| 6-7 | what the seat is; the two sheets that show it, and what not to copy from them | reference | MANOR |
| 8-9 | heading of the composition rules | reference | MANOR |
| 10-11 | realistic unless the GM says otherwise; a review never pushes a drawing past the record | decision H | the decision. It quotes him, so his words go to the dated rulings file. MANOR names the decision |
| 12, the rule | walls, gates, the postern, the service gate, prisoners, the granary's place, the cart route | decision | `GATEWAYS_KEPT_OPEN`, for the openings' widths and the way kept clear; `BUILDINGS_TAKE_RECORDED_FORM`, for the granary on the office side: T30's or T32's, written there once. Check `gate_widths`; `building-review` asks the route |
| 12, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 13, the rule | guest doors open on courts, service doors on work space | decision | `DOORS_SHOW_THE_WAY_IN`: T30's or T32's, written there once. `building-review` asks it |
| 13, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 14, the rule | two courts and the divider's gate | decision | `SHEET_BUILDINGS_RING_COURTS`: T30's or T32's, written there once. Check `two_court_zoning` |
| 14, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 15, the rule | the office hall, its rooms and the hearing court | decision | `BUILDINGS_SIZED_FROM_RECORD`, each room at its own size; `ATTESTED_FORMS_ROLLED`, the court's floor: T30's or T32's, written there once. |
| 15, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 16, the rule | the residence's size and doors, the rear strip, the kitchen garden | decision | `BUILDINGS_SIZED_FROM_RECORD`, `KITCHEN_GARDENS_GET_SUN`, `SHEET_BUILDINGS_RING_COURTS` for the rear, `ATTESTED_FORMS_ROLLED` for the garden's site and its size: T30's or T32's, written there once. Checks `size_bands`, `garden_sun` |
| 16, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 17, the rule | one shrine, smaller than the residence | decision | `COMPOUND_SHRINE_ONE_MODEST`: T30's or T32's, written there once. Checks `one_compound_shrine`, `shrine_tree` |
| 17, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 18, the rule | wells, latrines, fire-water tubs | decision | `PRIVIES_BY_ZONE`, `FIRE_TUBS_AT_ENTRANCES`: T30's or T32's, written there once. Checks `privies_by_zone`, `fire_water_distribution` |
| 18, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 19 | the bench's own notice board | reference | MANOR. Check `notice_board_adrift` |
| 20, the rule | the practice ground, and no dojo | decision | `BUILDINGS_TAKE_RECORDED_FORM`, `BUILDINGS_SIZED_FROM_RECORD`: T30's or T32's, written there once. |
| 20, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 21-22, the rule | a compound is mostly open ground | decision | `SHEET_BUILDINGS_RING_COURTS`: T30's or T32's, written there once. Checks `coverage_band`, `perimeter_hugging` |
| 21-22, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |

## `building-programs/part-4.md` (38 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-38 | the manor's required items, 28 rows, between the program's markers | reference | MANOR, written there by `make building-programs`. The source is `types.json` and is not touched |

## `building-programs/part-5.md` (56 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-6 | the note under the table, written from `types.json` (`notes`), and the closing marker | reference | MANOR, by the same command. `MODE`, `STALE`: it names `interactive/compound_kinds/`, which is `rust/gate/crates/registry/src/kinds.rs` now. The words stand in `types.json`, line 29, and change there |
| 7-8 | staffing and sizing anchors from the campaign notes | reference | MANOR |
| 9-11 | heading of the knobs | reference | MANOR |
| 12, the rule | knob 1, tier: where a capital magistrate's staff live | decision | `ATTESTED_FORMS_ROLLED`: T30's or T32's, written there once. |
| 12, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 13 | knob 2, posting wealth | reference | MANOR |
| 14 | knob 3, granary weight | reference | MANOR. `MODE` |
| 15, the rule | knob 4, the armory's site and the garrison | decision | `ATTESTED_FORMS_ROLLED`: T30's or T32's, written there once. Check `armory_site` |
| 15, the rest | the same, as this type has it: which, where and how big | reference | MANOR, naming the decision |
| 16 | knob 5, staff housing | reference | MANOR. `MODE` |
| 17 | knob 6, tenure | reference | MANOR |
| 18 | knob 7, the resident's particulars, designed with the GM | reference | MANOR |
| 19-20 | knob 8, what is posted at the gate | reference | MANOR |
| 21-22 | heading "Country shrine (a village district's shrine)" | reference | SHRINE, its words unchanged |
| 23-28 | 6 claims: the resident monk, no fence, the grove, the ground, the precinct's size | reference | SHRINE |
| 29-35 | 7 claims: the axis, the arches, their count and pitch | reference | SHRINE |
| 36-43 | 8 claims: the hall and the dwelling, its kitchen, entry, privy and garden | reference | SHRINE |
| 44-56 | 12 claims: the basin, the well, the sacred tree, the approach, the bell tower's band | reference | SHRINE |

## `building-programs/part-6.md` (47 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-10 | 6 claims: donated stonework, lanterns, no lesser buildings | reference | SHRINE |
| 11-16 | 6 claims: the burial ground, no office, the tax-free fields | reference | SHRINE |
| 17-18 | 2 claims: fire-water tubs | reference | SHRINE |
| 19-33 | 15 claims: the knobs, and two sizes set among them | reference | SHRINE |
| 34-41 | 8 claims: the sizes of the sanctuary, hall and dwelling; the plinth; the privy | reference | SHRINE |
| 42-47 | 5 claims: staffing, no village temple, a burial ground outside the grove or apart, the dwelling's band | reference | SHRINE |

## `building-programs/part-7.md` (44 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-6 | what the shrine is and the sheet that shows it | reference | SHRINE |
| 7-8 | the monk lives here, and the two forms this setting does not draw | reference | SHRINE. The ruling is in `specs/254-country-shrine/request.md` |
| 9-10 | heading of the composition rules | reference | SHRINE |
| 11, the rule | no fence round the precinct or the sanctuary | decision | `COUNTRY_SHRINE_LAYOUT`: T30's or T32's, written there once. Check `no_precinct_enclosure` |
| 11, the rest | the same, as this type has it: which, where and how big | reference | SHRINE, naming the decision |
| 12, the rule | the kitchen garden where it gets its sun; the wood on the sides its knob gives | decision | `KITCHEN_GARDENS_GET_SUN`; `ATTESTED_FORMS_ROLLED`, the wood's sides: T30's or T32's, written there once. Check `garden_sun` |
| 12, the rest | the same, as this type has it: the precinct holds the grove; its size | reference | SHRINE, naming the decision |
| 13, the rule | arch, hall and sanctuary on one line; the arches' count and spacing | decision | `COUNTRY_SHRINE_LAYOUT`; `ATTESTED_FORMS_ROLLED`, the arches' count: T30's or T32's, written there once. Checks `sanctuary_on_axis`, `arch_on_approach`, `matches_map` |
| 13, the rest | the same, as this type has it: which, where and how big | reference | SHRINE, naming the decision, with its quotation |
| 14, the rule | the hall and the monk's home under one roof; the monk's garden gets its sun | decision | `COUNTRY_SHRINE_LAYOUT`; `KITCHEN_GARDENS_GET_SUN`: T30's or T32's, written there once. Checks `hall_at_an_end`, `garden_sun` |
| 14, the rest | the same, as this type has it: which, where and how big | reference | SHRINE, naming the decision |
| 15 | the basin by the innermost arch | reference | SHRINE. Check `well_clear_of_arch` |
| 16 | the sacred tree; what is not drawn | reference | SHRINE |
| 17, the rule | the burial ground, in the yard or apart | decision | `ATTESTED_FORMS_ROLLED`; `SHEET_FOLLOWS_ITS_MAP`, where a map draws it: T30's or T32's, written there once. |
| 17, the rest | the same, as this type has it: which, where and how big | reference | SHRINE, naming the decision |
| 18 | no office, no required bell, fields off the sheet | reference | SHRINE |
| 19-20, the rule | fire-water tubs | decision | `FIRE_TUBS_AT_ENTRANCES`: T30's or T32's, written there once. |
| 19-20, the rest | the same, as this type has it: which, where and how big | reference | SHRINE, naming the decision |
| 21-44 | the shrine's required items, 18 rows, between the program's markers | reference | SHRINE, written there by `make building-programs` |

## `building-programs/part-8.md` (22 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-7 | the note under the table, written from `types.json`, and the closing marker | reference | SHRINE, by the same command |
| 8-9 | heading of the knobs | reference | SHRINE |
| 10 | knob 1, one roof or two buildings | reference | SHRINE |
| 11 | knob 2, the bell tower | reference | SHRINE |
| 12 | knob 3, the dedication: no default, named with the GM | reference | SHRINE |
| 13, the rule | knob 4, the grove and the burial ground follow the map, or are rolled where there is none | decision | `SHEET_FOLLOWS_ITS_MAP`, `ATTESTED_FORMS_ROLLED`: T30's or T32's, written there once. Check `matches_map` |
| 13, the rest | the same, as this type has it | reference | SHRINE, naming the decisions |
| 14 | knob 5, wealth | reference | SHRINE |
| 15 | knob 6, the farmers' stage | reference | SHRINE |
| 16 | knob 7, the sumo ring | reference | SHRINE |
| 17, the rule | knob 8, the grove's form | decision | `ATTESTED_FORMS_ROLLED`: T30's or T32's, written there once. |
| 17, the rest | the same, as this type has it: which, where and how big | reference | SHRINE, naming the decision. It gives the GM an answer that is in no record of his: the list's table has it |
| 18-19, the rule | knob 9, the sanctuary's width | decision | `ATTESTED_FORMS_ROLLED`: T30's or T32's, written there once. |
| 18-19, the rest | the same, as this type has it: which, where and how big | reference | SHRINE, naming the decision. The Python expression is the roll's exact definition, which `rust/mode_a/src/compound/roll.rs` reproduces: kept, with that file named |
| 20-21 | size anchors | reference | SHRINE |
| 22 | staffing and income | reference | SHRINE |
