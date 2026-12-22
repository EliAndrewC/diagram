# The building programs sorted

Load this file when: you need the line for a passage of `docs/guidance/maps/building-programs.md` or one of its eight parts.
[`guidance-programs.md`](../guidance-programs.md) says how to read a line and answers the three questions for each letter.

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
| 12 | walls, gates, the postern, the service gate, prisoners, the granary's place, the cart route | reference | MANOR. Check `gate_widths`; `building-review` asks the route |
| 13 | guest doors open on courts, service doors on work space | reference | MANOR. `building-review` asks it |
| 14 | two courts and the divider's gate | reference | MANOR. Check `two_court_zoning` |
| 15 | the office hall, its rooms and the hearing court | reference | MANOR |
| 16 | the residence's size and doors, the rear strip, the kitchen garden | reference | MANOR. Checks `size_bands`, `garden_sun` |
| 17 | one shrine, smaller than the residence | reference | MANOR. Checks `one_compound_shrine`, `shrine_tree` |
| 18 | wells, latrines, fire-water tubs | reference | MANOR. Checks `privies_by_zone`, `fire_water_distribution` |
| 19 | the bench's own notice board | reference | MANOR. Check `notice_board_adrift` |
| 20 | the practice ground, and no dojo | reference | MANOR |
| 21-22 | a compound is mostly open ground | reference | MANOR. Checks `coverage_band`, `perimeter_hugging` |

## `building-programs/part-4.md` (38 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-38 | the manor's required items, 28 rows, between the program's markers | reference | MANOR, written there by `make building-programs`. The source is `types.json` and is not touched |

## `building-programs/part-5.md` (56 lines)

| lines | passage | kind | new place and marks |
|---|---|---|---|
| 1-4 | the part's header | dead | - |
| 5-6 | the note under the table, written from `types.json` (`notes`), and the closing marker | reference | MANOR, by the same command. `MODE`: the words stand in `types.json` and change there |
| 7-8 | staffing and sizing anchors from the campaign notes | reference | MANOR |
| 9-11 | heading of the knobs | reference | MANOR |
| 12 | knob 1, tier | reference | MANOR |
| 13 | knob 2, posting wealth | reference | MANOR |
| 14 | knob 3, granary weight | reference | MANOR. `MODE` |
| 15 | knob 4, the armory's site and the garrison | reference | MANOR. Check `armory_site` |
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
| 11 | no fence round the precinct or the sanctuary | reference | SHRINE. Check `no_precinct_enclosure` |
| 12 | the precinct holds the grove; its size | reference | SHRINE |
| 13 | arch, hall and sanctuary on one line; the arches' count and spacing | reference | SHRINE, with its quotation. Checks `sanctuary_on_axis`, `arch_on_approach`, `matches_map` |
| 14 | the hall and the monk's home under one roof | reference | SHRINE. Check `hall_at_an_end` |
| 15 | the basin by the innermost arch | reference | SHRINE. Check `well_clear_of_arch` |
| 16 | the sacred tree; what is not drawn | reference | SHRINE |
| 17 | the burial ground, in the yard or apart | reference | SHRINE |
| 18 | no office, no required bell, fields off the sheet | reference | SHRINE |
| 19-20 | fire-water tubs | reference | SHRINE |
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
| 13 | knob 4, the grove and the burial ground follow the map | reference | SHRINE. Check `matches_map` |
| 14 | knob 5, wealth | reference | SHRINE |
| 15 | knob 6, the farmers' stage | reference | SHRINE |
| 16 | knob 7, the sumo ring | reference | SHRINE |
| 17 | knob 8, the grove's form | reference | SHRINE |
| 18-19 | knob 9, the sanctuary's width | reference | SHRINE. `STALE`: the roll is given as a Python expression, and no Python is left |
| 20-21 | size anchors | reference | SHRINE |
| 22 | staffing and income | reference | SHRINE |
