# Building, pop-up and package guidance sorted: part 1

Part 1 of [guidance-buildings.md](../guidance-buildings.md), which says what each column, mark and new place means. This part holds the two
indexes, `buildings.md` and its parts 1 to 4.

## docs/guidance/CLAUDE.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-4 | what the folder is; the process guidance stands in `docs/process/` | dead: the folder goes | none |
| 5-8 | the index line for `engine/` | dead: the folder goes | none; the new homes are indexed where they stand |
| 9-10 | the index line for `maps/` [mode] | dead: the folder goes | none; as above |
| 11-11 | the index line for `research/`, whose one-liners are in `research/CLAUDE.md` | dead: the folder goes | none; `research/CLAUDE.md` stands |

## docs/guidance/maps/CLAUDE.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-4 | what the folder is, and that a folder named as an `.md` holds its parts | dead: the folder goes | none |
| 5-5 | when to read `usage.md` | reference | the root `CLAUDE.md`'s table, which has the line; it follows T31's new place |
| 6-6 | when to read `buildings.md` [mode] | reference | the index `buildings/CLAUDE.md` (new), for DRAWING |
| 7-7 | when to read `building-programs.md` | reference | the same index, beside it |
| 8-8 | when to read `migration-plan.md` | reference | the root `CLAUDE.md`'s table, which has the line; it follows T31's new place |
| 9-10 | when to read `modals.md`, and what its parts hold | reference | the index `l7r/diagram/interactive/CLAUDE.md`, for MODALS |
| 11-11 | when to read `modals-particular.md` | reference | the same index, one line with the one above |
| 12-12 | when to read `package-boundary.md` [mode] | dead: its question is settled (part 3 of this list) | none; the line deleted by T45 |

## docs/guidance/maps/buildings.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-4 | title; the record behind the rules is `research/contents.json#compounds`, read to change a rule and not to follow it [mode] | reference | DRAWING, its head |
| 5-5 | the scope (manors, magistracies, temples, keeps, battlefields), read the usage guide first, copy Ochiba's sheet as the template [mode] | reference | DRAWING, its head; "hand-authored in SVG" is corrected: two sheets are generated |
| 6-19 | the list of the nine parts | dead: the old split | none; T65's split writes its own |

## docs/guidance/maps/buildings/part-1.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-4 | the part's own head [mode] | dead: the old split | none |
| 5-8 | heading "Scale"; claims: plan scale (3 px = 1 ft), scale bar (90 px) | reference | DRAWING "Scale" |
| 9-9 | claim: captions declared, placed by the one placer | reference | DRAWING "Scale", beside `CAPTIONS_PLACED_BY_ONE_PLACER` |
| 10-10 | claim: true size for every footprint; what diverges is stroke floors, location markers and bales [GM: the bales] | reference | DRAWING "Scale", beside `MAPS_DRAWN_TRUE_SIZE` |
| 11-11 | claim: the well's ~22 px location marker | reference | DRAWING "Wells" |
| 12-12 | claim: buildings at true size, the GM's ruling of 2026-07-21 [Q] | reference | DRAWING "Scale"; its pointer follows the ruling to `rulings-2026-07-21.md` (T28) |
| 13-14 | claims: the main gate's passage by form; a pillar ~1 ft, a guess | reference | DRAWING "Walls and gates" |
| 15-16 | claim: the magistrate's house, 49 to ~67 tsubo; Ochiba's and Ubame's larger on purpose | reference | DRAWING "Inner court" |
| 17-18 | 3 px = 1 ft; every sheet carries the scale bar, its form and corner; each feature sanity-checked in real feet | decision | `SHEET_LABELS_SAY_UNSEEN` (the bar), `MAPS_DRAWN_TRUE_SIZE` (the check in feet); the bar's measures: DRAWING "Scale" |
| 19-20 | captions are declared and never placed: how a sheet declares one, what the placer does, what stops the render | decision | `CAPTIONS_PLACED_BY_ONE_PLACER`; how to write a declaration (`data-names`, `data-cont`, `make sheet-render`): DRAWING "Captions" |
| 21-22 | everything with a footprint at true size; the ~2x glyph doctrine retired; strokes and location markers the exceptions; the bales a third [GM: the bales]; a stroke floor is no area license; buildings are not glyphs; "grand" sets a direction and not a size | decision | `MAPS_DRAWN_TRUE_SIZE`; "roughly to scale", the usage heading it cites, is T31's to correct |
| 21-22 | in the same paragraph: a size written in this file is no evidence for itself and is re-derived; the house at the record's size, Ochiba's and Ubame's a deviation never copied | decision | `BUILDINGS_SIZED_FROM_RECORD`; the houses' figures: DRAWING "Inner court" |
| 21-22 | in the same paragraph: which marks were redrawn that day, and which past sizes had been wrong | dead: events; git and the two sheets' notes hold them | none |
| 23-25 | heading "Sheet conventions"; claim: canvas, palette, patterns, north, title, crop, label sizes | reference | DRAWING "Sheet" |
| 26-27 | claim: the main gate in the south wall | reference | DRAWING "Walls and gates" (said again at part 2 line 48: kept once) |
| 28-29 | the working canvas, 1200 x 900, and the root font | reference | DRAWING "Sheet" |
| 30-53 | the palette: 17 elements with fill and stroke | decision | `SHEET_PALETTE_BY_ROLE` holds that a kind takes its role's color; the table itself: DRAWING "Sheet" |
| 54-55 | the pattern library, and how a new pattern is named and added to the template | reference | DRAWING "Sheet" |
| 56-57 | north at top, no compass rose | decision | `SHEET_LABELS_SAY_UNSEEN` |
| 56-57 | on the same line: a walled compound's main gate faces south, where nothing else decides it (the condition is its claim's, line 26, and 0123's; this line leaves it out) | decision | `SHEET_BUILDINGS_RING_COURTS`, its rule `gate_faces_south` |
| 58-59 | the title block just above the compound; no summary line that says what the plan shows | decision | `SHEET_LABELS_SAY_UNSEEN`; the type sizes: DRAWING "Sheet" |
| 60-61 | the frame cropped tight to the ink; a road that leaves runs off the edge; what sits where so that nothing forces slack | decision | `SHEET_FRAMED_TO_INK` |
| 62-63 | the label sizes by class | reference | DRAWING "Sheet" |
| 64-70 | heading "Period defaults"; claims: civil features Edo, detention held and did not punish, military features Sengoku, the L5R divergences | reference | DRAWING "Period" |
| 71-74 | where unsure, civil features follow Edo and military ones Sengoku, with the features named | decision | `PERIOD_DEFAULTS_EDO_SENGOKU` |
| 75-77 | L5R divergences never "corrected": grand Inari halls in Fox lands, the temple hierarchy | decision | `PERIOD_DEFAULTS_EDO_SENGOKU`, its exceptions |
| 78-79 | who handles night soil, and the word "burakumin" in place of "eta" | dead: the GM's `setting/castes.md` holds all of it (lines 83-88 and 92) | none; DRAWING "Privies" keeps a pointer to it |
| 80-81 | where the sizing notes of the setting are | reference | DRAWING "Period" |

## docs/guidance/maps/buildings/part-2.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-4 | the part's own head [mode] | dead: the old split | none |
| 5-8 | heading "Design notes and the review gate"; a `NONE` claim | reference | DRAWING "Notes and review" |
| 9-10 | each sheet keeps a notes file: program, every knob, particulars, deliberate choices, review log; written before the review [mode] | decision | `SHEET_NOTES_HOLD_INTENT`; the path it gives, `pool/<subject>.notes.md`, is corrected to `pool/<tier>/<map>/<map>.notes.md` |
| 11-11 | the gate is a review "not a scripted validator" [mode] | dead: 44 scripted checks stand in `rust/mode_a/src/audit/registry.rs`, run on the pool's sheets by the pool sweep | none |
| 11-14 | the author does not review their own plan: `building-review` before a sheet is done, on its occasion | decision, existing | `REVIEW_OWED_ON_OCCASION`, which has it; its citation moves with DRAWING "Notes and review" |
| 15-15 | two rounds at most; an overrule recorded with its reason in the review log | reference | already in `docs/process/reviews.md`; the log's half joins `SHEET_NOTES_HOLD_INTENT` |
| 16-17 | one reviewer for every building type; a type's knowledge goes in its program, never in a new agent | reference: nothing can hold it | NEW TYPE, and one line in `.claude/agents/building-review.md` |
| 18-20 | a review that missed a category: the general rule first, then a required sweep [mode] | reference | already in `docs/process/feature-work.md`, "Subagent-check TDD", steps 1 and 4 |
| 21-21 | shown to fire on the unfixed map, through a general agent that reads the edited file | reference | already there, step 2 and the gotcha; one clause it lacks is added: leave a wrong size in the documents in place for that run |
| 22-27 | then the map fixed, the agent run again, the example recorded; it applies to both building reviewers [mode] | reference | already there, steps 3 and 5; "correct the document that held the wrong size" is added to step 3 |
| 28-33 | heading "Building vocabulary": reuse it, and add a new feature to it | reference | DRAWING, its head |
| 34-36 | heading "Walls and gates"; claim: wall stroke 3 ft, each side its own line | reference | DRAWING "Walls and gates" |
| 37-38 | claims: the main gate's two forms; the opening's ink pulled back half a stroke | reference | the same |
| 39-39 | claim: the threshold stones, canon; their place and Ochiba's size this project's | reference | the same |
| 40-41 | claims: the divider ~2 ft; structures a foot or two off a wall | reference | the same |
| 42-43 | claims: the gatehouse, beside the gate or behind it; its setback a guess | reference | the same |
| 44-45 | claims: a side gate 5-8 ft; a cart gate in that band | reference | the same |
| 46-46 | claim: gate posts about 2 ft by convention, longer across the wall on the generated plans [GM: larger than the pillar they stand for] | reference | the same |
| 47-48 | claims: no salt wards; the main gate in the south wall | reference | the same |
| 49-50 | claim: a divider between the office court and the residence court | reference | the same |
| 51-51 | the compound wall drawn as separate lines, so an opening is a gap | reference | the same |
| 52-52 | the main gate: a one-bay gate or a gate range, rolled by plan | decision | `ATTESTED_FORMS_ROLLED`; the two forms' measures and the posts [GM: as line 46]: DRAWING "Walls and gates" |
| 52-52 | on the same line: the opening is never wider than the passage | decision | `GATEWAYS_KEPT_OPEN` |
| 53-53 | a side gate and a cart gate, 5-8 ft clear, and what a wicket is not | decision | `GATEWAYS_KEPT_OPEN` (the floor, `GATE_MIN_FT`); the surviving gates measured: DRAWING "Walls and gates" |
| 54-54 | an opening is as wide as its ink leaves it: pull each end back by half a stroke | decision | `GATEWAYS_KEPT_OPEN` |
| 54-54 | on the same line: how the three sheets were once drawn 3 ft narrow | dead: an event; the red fixture `ochiba-capped-gates-red.svg` holds it | none |
| 55-55 | threshold stones a pair beside the road, never in the passage | decision | `GATEWAYS_KEPT_OPEN`; the stones' size, color and annotation: DRAWING "Walls and gates" |
| 56-56 | the divider's stroke and color, with its own gate | reference | DRAWING "Walls and gates" |
| 57-57 | structures abut a wall and never stand in it, privies and curbs too; one that is part of the wall has the wall broken around it | decision | `STRUCTURES_ABUT_WALLS` |
| 57-57 | on the same line: the check must keep the privy's color and must name a structure, where the occlusion check need not | reference | a comment above `structures_on_walls` (`rust/mode_a/src/audit/checks/walls.rs`), where its next editor stands |
| 58-59 | the gatehouse beside the gate or behind it, by its knob | decision | `ATTESTED_FORMS_ROLLED`; its measures: DRAWING "Walls and gates" |
| 58-59 | on the same line: a gatehouse never spans the opening | decision | `GATEWAYS_KEPT_OPEN` |
| 60-61 | no salt heaps or other wards at a gate; Ochiba's stones are canon and stay | decision | `BUILDINGS_TAKE_RECORDED_FORM` |

## docs/guidance/maps/buildings/part-3.md

Every line but the head is a `Research:` claim, which stays with the drawing document (the claims tools read it there).

| lines | passage | kind | new place |
|---|---|---|---|
| 1-6 | the part's own head [mode], and the heading "Outer court" | dead: the old split; the heading is kept | DRAWING "Outer court" for the heading |
| 7-10 | claims: the office hall, its rooms' sizes, the study's own door, the clerks beside the dais (a deviation) | reference | DRAWING "Outer court" |
| 11-14 | claims: the hearing court roofed, its cart slot, its mats and their size | reference | the same |
| 15-17 | claims: the kura granary's door on the apron; the tax archive's size; its second use as a strongroom, a guess | reference | the same |
| 18-23 | claims: the stable, its stalls, passage, grooms' room, door, and its rank below the barracks | reference | the same |
| 24-25 | claims: the cell, and that it is kept well under the barracks | reference | the same |
| 26-28 | claims: the granary's rank by the rice held; the tax archive's plaster fill | reference | the same |
| 29-29 | claim: the barracks a long narrow row of dwellings | reference | the same |
| 30-32 | claims: the granary's two forms, its vents not drawn, its label | reference | the same |
| 33-35 | claims: the granary on the office side; at the head of a column; below a barracks | reference | the same |
| 36-37 | claims: the granary's size; one storehouse at the office | reference | the same |
| 38-41 | claims: the practice ground, its place, and its sharing with carts or muster | reference | the same |
| 42-44 | claims: striking posts, weapon rack, the area for each samurai who drills | reference | the same |
| 45-47 | claims: no fire gap round the charcoal store; the bales about 4 ft long by convention [GM: drawn larger than the record's 2 to 2.5 ft]; the weighing floor | reference | the same |
| 48-49 | claims: the archery lane; the forecourt inside the main gate | reference | the same |
| 50-52 | claims: a watch of ten to twenty; the hearing court's posts | reference | the same |

## docs/guidance/maps/buildings/part-4.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-4 | the part's own head [mode] | dead: the old split | none |
| 5-5 | the office hall: its rooms in their order | reference | DRAWING "Outer court" |
| 5-5 | on the same line: each room at its own size, never a remainder split | decision | `BUILDINGS_SIZED_FROM_RECORD`; the sizes: DRAWING "Outer court" |
| 5-5 | on the same line: where the armory stands and which end bay it takes are rolled, and the row and the study's side follow | decision | `ATTESTED_FORMS_ROLLED`, held by `armory_site`; the roll's names: DRAWING "Outer court" |
| 5-5 | on the same line: it backs the divider | decision | `SHEET_BUILDINGS_RING_COURTS` |
| 5-5 | on the same line: the courtroom is a room of the hall and no stage of its own | decision | `BUILDINGS_TAKE_RECORDED_FORM` |
| 6-6 | the hearing court is roofed and stands south of the dais, never the open white court of period drama | decision | `BUILDINGS_TAKE_RECORDED_FORM`; the floor, posts, slot and mats: DRAWING "Outer court" |
| 7-7 | the tax archive at most ~450 sq ft | decision | `BUILDINGS_SIZED_FROM_RECORD`; its fill, door mark and contents: DRAWING "Outer court" |
| 8-8 | the stable: three bays, stalls one ken wide, passage, grooms' room | decision | `BUILDINGS_TAKE_RECORDED_FORM`; the depths and the dashed edges: DRAWING "Outer court" |
| 8-8 | on the same line: smaller than the barracks | decision | `BUILDINGS_SIZED_FROM_RECORD` |
| 9-9 | the cell small, for remand, never a large block of cells, well under the barracks | decision | `BUILDINGS_SIZED_FROM_RECORD`; its measures and lattice: DRAWING "Outer court" |
| 10-10 | the barracks a long narrow row of dwellings, a door to each, never one common room, no bunks | decision | `BUILDINGS_TAKE_RECORDED_FORM`; its measures and who housed whom where: DRAWING "Outer court" |
| 10-10 | on the same line: larger than the stable | decision | `BUILDINGS_SIZED_FROM_RECORD` |
| 11-11 | the granary's two forms | decision | `ATTESTED_FORMS_ROLLED`; each form's marks: DRAWING "Outer court" |
| 11-11 | on the same line: 36 ft deep or less; ranked by the rice its office holds | decision | `BUILDINGS_SIZED_FROM_RECORD` |
| 11-11 | on the same line: one storehouse, on the office side, never in the household's court | decision | `BUILDINGS_TAKE_RECORDED_FORM` |
| 11-11 | on the same line: labeled `granary` and not `rice granary` | decision | `SHEET_LABELS_SAY_UNSEEN`, its rule that a label is true |
| 12-13 | the practice ground is open ground beside the watch, never a dojo by default | decision | `BUILDINGS_TAKE_RECORDED_FORM`; the rack, the posts, the archery lane: DRAWING "Outer court" |
| 12-13 | in the same passage: sized at about 90-135 sq ft for each samurai who drills there | decision | `BUILDINGS_SIZED_FROM_RECORD`; asked at part 9 line 45 |
