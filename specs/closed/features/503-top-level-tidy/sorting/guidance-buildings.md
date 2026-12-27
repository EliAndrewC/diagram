# The building, pop-up and package guidance sorted (T30, 2026-12-22)

A line for each rule or passage of the two indexes and of `buildings`, `modals`, `modals-particular` and `package-boundary`, by FR-020's
standard: 305 rows over 20 files. 139 name a decision, 8 one that exists, 123 are reference and 35 dead. Moved so far: `package-boundary`, by T45.
Corrected by T35 on the findings of [`readings/guidance-b-1.md`](../readings/guidance-b-1.md).

- [part-1.md](guidance-buildings/part-1.md): the indexes; `buildings.md` and its parts 1 to 4
- [part-2.md](guidance-buildings/part-2.md): its parts 5 to 9
- [part-3.md](guidance-buildings/part-3.md): the pop-up rules; `package-boundary.md`

## How to read a line

**Lines** are the source's own, first to last. A line of the source that holds more than one passage has a row for each, the later ones
opening "on the same line". **Kind** is `decision` (all three parts answered below), `decision, existing`, `reference` or `dead`.

**Marks.** [GM]: at odds with a ruling of his, which is named. [mode]: worded by a mode, to be reworded as it moves. [Q]: quotes the GM;
where it becomes a decision his words leave it, for a dated rulings file unless a `request.md` holds them. [waits]: joins a decision still
to be converted.

**New places**, by short name. Under T57 `l7r/diagram/` becomes `map-data/`; whichever of the moves lands second takes the other's path.

- **DRAWING**: `l7r/diagram/buildings/drawing.md` and its parts, beside `types.json`, which declares the same buildings. It stays one
  document read whole from a head and `part-N.md` files, because the claims tools read it so (`rust/gate/crates/core/src/split_doc.rs`).
- **CHECKLIST** and **NEW TYPE**: `checklist.md` and `new-type.md` in the same folder, with a `CLAUDE.md` there as the index.
- **MODALS**: `l7r/diagram/interactive/modals.md`, beside the modal files it is about.

**A `Research:` claim is never moved into a decision.** The claims tools read claims in the drawing document and in code, not in
`docs/process/`, so a claim stays there, beside the measures, and the decision's `why.md` names the research page. That is why a rule often
has two rows, one for its claim and one for itself.

## The decisions

All are about maps, and take the mark T28 makes. The names are proposals. **Otherwise**: how it could have gone. **Broken**: the wrong
result. **Held**: what holds it; a check named alone is one of `rust/mode_a/src/audit/registry.rs`.

| decision | the choice | otherwise | broken | held by |
|---|---|---|---|---|
| `MAPS_DRAWN_TRUE_SIZE` (T28's) | what has a footprint is drawn at its real size | glyphs enlarged to be seen, as they were at ~2x until 2026-07-21 | a mark claims a size nothing had | T28's question to the reviewers; the scale cited in code |
| `CAPTIONS_PLACED_BY_ONE_PLACER` | a sheet declares its captions and one placer seats them | seats written by hand, as before feature 266 | captions over ink, or adrift from what they name | the render, which seats every caption and stops at one that names nothing (`rust/mode_a/src/caption_place.rs`) |
| `SHEET_LABELS_SAY_UNSEEN` | a sheet's words say what the drawing cannot | a key, a compass, a summary line, a label on each gate | clutter that is always true, or a label that is false | `sheet_furniture`, `scale_bar_present`; CHECKLIST for the wording, its line 28 among them. Whether a label or a note is there at all is this one's; which words it uses is `MAP_LABEL_WORDS` (T31's B) |
| `SHEET_FRAMED_TO_INK` | the frame ends at the ink, and a road that leaves runs through it | a fixed canvas; surroundings filled in | empty margins; a road that reads as a dead end | `viewbox_cropped`, `roads_leave_the_frame` |
| `SHEET_PALETTE_BY_ROLE` | a building takes its role's color | colors chosen sheet by sheet | a stable that reads as a house | `palette_roles` |
| `DRAWN_INK_HAS_A_KIND` (one with T29's list) | every drawn thing is tagged with what it is | only main features tagged | the page cannot say what was clicked, and a check misses it | the census in `rust/mode_a/src/sheet/hand.rs`, which fails the sheet |
| `GLYPHS_DRAWN_IN_PLAN` | a fixture is drawn as seen from above | an elevation, as Ubame's arch was | a front view lying in a plan | `arch_in_plan`, `well_gear` |
| `SHEET_NOTES_HOLD_INTENT` | what the drawing cannot say stands in its notes file | intent left in the commit or a session | a reviewer "corrects" a deliberate choice, or raises a settled one again | CHECKLIST; `building-review`, which reads the notes against the sheet |
| `PERIOD_DEFAULTS_EDO_SENGOKU` | where unsure, civil features follow Edo and military ones Sengoku, but for the setting's own differences | one period for all | a compound of mixed times, or canon "corrected" | `CANON` claims in DRAWING; `building-review`'s plausibility pass; a question to add to CHECKLIST |
| `BUILDINGS_TAKE_RECORDED_FORM` | each building takes the form the record gives its use | the familiar image: an open white court, one great barracks room, a dojo | a house that reads as a barracks | `lodging_entrances`, `stall_width`, `veranda_depths`; the generator's refusal of a granary in the household's court; `building-review`'s interior sweep. It does not hold that servants never lodge behind the house: its line 70 lists their quarters among what filled the rear, so that sentence changes when this is written |
| `BUILDINGS_SIZED_FROM_RECORD` | sizes and their order come from the record, and a size in our own documents proves nothing | sizes by eye, or copied from another sheet | a kitchen larger than the family's rooms | `size_bands`, `size_hierarchy`; `size-audit`; CHECKLIST for the house, which has no band |
| `SHEET_BUILDINGS_RING_COURTS` | buildings stand at the edges round named open courts, the office in front and the household behind; where nothing else decides, the main gate is in the south wall | buildings spread evenly, or the walls drawn in to hide slack | an unnamed void in the middle, or a rear strip of nothing | `two_court_zoning`, `perimeter_hugging`, `coverage_band`; the generator's refusal of an unnamed void. The gate's side: nothing asks it today, so a question to add to CHECKLIST |
| `GATEWAYS_KEPT_OPEN` | an opening is as wide as its ink leaves it, and nothing stands in it | widths read from coordinates; stones centered in the gate | a cart cannot pass; a gate 3 ft narrower than claimed | `gate_widths`, `passage_blockers`, `postern_approach`, `gate_feeds_its_road` |
| `STRUCTURES_ABUT_WALLS` | a building stands clear of a wall's face, or the wall is broken round it | ink laid over ink | a porch standing in a wall | `structures_on_walls` |
| `DOORS_SHOW_THE_WAY_IN` | each lodging shows its door, set in its own wall, opening on the right ground | doors left out, or drawn as slabs outside | a sealed box, or a door to nowhere | `doors_off_their_walls`, `floating_doors`, `lodging_entrances`; `building-review`'s circulation pass |
| `FIRE_TUBS_AT_ENTRANCES` | fire water stands outside each wooden building, by its door and against its wall | a token pair in a corner | a tub no gutter fills or no one can reach | `fire_water_adrift`, `tubs_off_their_doors`, `fire_water_distribution`, `tubs_in_buildings`, `tubs_on_wells` |
| `PRIVIES_BY_ZONE` | privies are counted by the zones people use, the house's own built onto it | one or two for the compound | too few, or one alone in open ground | `privies_by_zone`; `building-review`'s siting pass |
| `COMPOUND_SHRINE_ONE_MODEST` | an office draws one small shrine, in a corner, by a tree | as many as a real office kept; a grove round it | two shrines on a sheet, or a sacred wood no source gives | `one_compound_shrine` counts them, `shrine_tree` measures the tree. The corner: nothing asks it today, so a question to add to CHECKLIST |
| `COUNTRY_SHRINE_LAYOUT` (one with T31's list) | an unfenced precinct on one axis: arch, hall, dwelling behind, sanctuary at the back | a walled precinct, as first drawn; the hall in the middle | a temple compound in a village's place | `sanctuary_on_axis`, `arch_on_approach`, `no_precinct_enclosure`, `hall_at_an_end` |
| `KITCHEN_GARDENS_GET_SUN` | a bed is drawn only where it gets its hours of sun | by the kitchen door whatever the shade | a garden where nothing grows | `garden_sun` |
| `TREES_ON_OPEN_GROUND` | a crown covers open ground alone, and may overlap another crown | crowns over roofs and walls, or kept apart | a tree growing through a building | `trees_overlap`, for buildings, furniture, walls, dividers, fences, glyphs and tubs. A caption: the placer, which seats captions clear of drawn circles (`rust/mode_a/src/caption_place/index.rs`). A way: nothing asks it today, so a question to add to CHECKLIST |
| `SHEET_FOLLOWS_ITS_MAP` | a place a settlement map draws is shown as that map shows it, but at the record's size | each sheet its own account of the place | a grove on the sheet and none on the map | `matches_map` |
| `ATTESTED_FORMS_ROLLED` (one with T32's list) | where the record gives two forms, each map rolls one from its seed and records it | the same form every time, or picked by hand | every compound alike, as no province was | `well_gear`, `armory_site`; the generator's rolls (`rust/mode_a/src/compound/roll.rs`); for the rest a question to add to CHECKLIST, whose line 49 asks that a knob is written down and not that it was rolled |
| `ROOM_BEFORE_PACKING` (one with T32's list) | what does not fit gets more room | squeezing, or hours of packing | buildings under their size | the generator's refusal, `rust/mode_a/src/compound/layout.rs` |
| `BUILDING_TYPE_DECLARED_ONCE` | a type is one declaration, read by the tables, the checks and the reviewer | a list for each | a table and a check that disagree | `make building-programs CHECK=1`; `rust/mode_a/src/types.rs`, which refuses a malformed one; NEW TYPE's checklist |
| `MODAL_ANSWERS_ITS_READER` | About answers a casual reader's questions, in order, at a length they will read | a list of what the record holds, or 250 words at most | a page nobody can picture the thing from | `modal-form`; the word band in `rust/gate/crates/bundle/src/record/bundle/modal.rs`; `modal-research`'s gaps |
| `MODAL_STATEMENT_ON_ITS_TAB` | each statement stands on the tab its evidence gives it: known, guessed or drawn so | one label for the whole feature, as before feature 319 | a known thing that opens "this is a guess" | `rust/gate/crates/registry/src/about.rs`, which refuses the old labels; `modal-form`, `modal-depiction` |
| `MODAL_ONE_FOR_EVERY_MAP` | one text serves every map, with a condition where a thing holds for some, and no word of the older maps | a text for each map | a statement false on the map it is read from | `rust/gate/crates/registry/src/conditions.rs`; `OLDER_MAPS` in `about.rs` |
| `MODAL_LINKS_WHAT_IT_RESTS_ON` | the links are exactly the pages the text rests on | all that is near the subject | a reader sent to a page that does not say it | `modal-research`, `modal-depiction`; `about.rs` for a drawing page out of place; `modal_split_pointer.rs` for the clause on splits |
| `MODAL_VOICE_PLAIN_HISTORY` | plain past tense, feet first, no talk of our record | the record's own voice | "no page states" read by a player | `BARRED` in `bundle/modal.rs`; `modal-form` |
| `MODAL_PARTICULAR_SPEAKS_CANON` | what is one place's own is told as canon, once, and checked less | sourced and searched like history | the setting hedged as doubtful, or a GM-only note shown | `Form: particular`, read by `about.rs`; `modal-research`'s canon check |

**Existing decisions joined.** `REVIEW_OWED_ON_OCCASION` is converted and has the rule already; its two citations move. Waiting to be
converted: `MODAL_ENTRY_DRIFT_CHECKED` and `RECORD_CHECKS_OWED_BY_WORDS`, for `modals/page-moved.md` alone.

**Borders with the other lists.** `BUILDINGS_TAKE_RECORDED_FORM` says which form a building has where the record gives one for its use;
`DRAWN_AS_THE_RECORD_SUPPORTS` (T31's H) says how far any drawing may go past what the record supports, and that the GM may say otherwise.
`MAP_LABEL_WORDS` and `NEW_MAP_AGREED_THEN_SHOWN` (T31's B and J) are named in part 9's rows and answered in T31's list.

**Kept apart on purpose.** Form and size are two: a barracks of the right size can still be one common room. Gateway and wall are two: a
building can stand in a wall far from any gate. The two shrine rules are two: an office's shrine and a village's are different places.

## At odds with a ruling of the GM's

1. Crowns "two may touch, no more" (part 8, lines 11 and 20): he ruled on 2026-09-27 that they may overlap. Part 7 line 43 and the
   check have his ruling; part 8 is corrected.
2. Marks drawn larger than the thing so that they can be seen: bales (part 1 lines 10 and 21, part 3 line 46), jizo (part 7 lines 29 and
   42), gate posts (part 2 lines 46 and 52). His ruling of 2026-07-21 has such a feature raised with him, never silently inflated. They are
   labeled, so not silent, but no record shows them raised. Asked about the aqueduct's banks on 2026-11-26 he allowed 2 px for
   legibility and nothing past legibility. T28 writes his exceptions down and names neither bales, jizo nor posts, so it is the task to say
   whether that answer covers them.
3. "Mode A" and "Mode B", which he ended on 2026-12-22: 29 rows marked [mode].
4. The package's names (`package-boundary.md`, lines 80 to 84), overtaken the same day.

## Words given to the GM with no record named beside them

Every "GM" in these files was looked at. The others name their record, or say themselves that none backs them. For these no `request.md`, no
rulings file and none of his setting notes was found; whoever moves one looks once more, and otherwise writes it as this project's rule:

| passage | what it gives him |
|---|---|
| `buildings/part-2.md` 57 | "GM rule, 2026-07-24", that a structure abuts a wall and never stands in it: `STRUCTURES_ABUT_WALLS` |
| `buildings/part-1.md` 66 and 68 | "the GM's setting decision", that civil features follow Edo and military ones Sengoku: `PERIOD_DEFAULTS_EDO_SENGOKU` |

## The roll written as a Python expression

`buildings/part-5.md` 31 and 55, `part-7.md` 34 and `building-programs/part-8.md` 18 give it. It is not stale: `rust/mode_a/src/compound/roll.rs`
reproduces that generator and quotes the expression as the roll's definition. It moves as it stands, with that file named beside it.

## Which files a program names

| file | named by | so it moves with |
|---|---|---|
| `docs/guidance/CLAUDE.md`, `docs/guidance/maps/CLAUDE.md` | none | T74, when the folder goes |
| `maps/buildings.md` and `buildings/part-1.md` to `part-9.md` | the head by path: `claims/units.rs` (`PROCEDURES`), `claims/report.rs` (`BASE_PATHS`), `cohort/src/push.rs`, `checks/gm_attributions.rs`; the parts by the head's name (`split_doc.rs`); a message in `audit/registry.rs` and one in `audit/report.rs`; two agent files | T65 |
| `maps/modals.md`, `modals/about.md`, `modals/references.md`, `modals/depiction.md` | by path: `reviews/agent_sync.rs`, which copies them into three agents; the first also by `bundle/modal.rs` and by messages in `registry/src/about.rs` and `conditions.rs`; the last two by `checks/documents/modal_split_pointer.rs` | T80 |
| `maps/modals/older-maps.md`, `maps/modals/page-moved.md` | not by path; their folder is in the `reads` list of `rust/gate/crates/reviews/Cargo.toml` | T80, with the rest of their document |
| `maps/modals-particular.md` | by path: `bundle/modal.rs`, which puts it in a particular modal's bundle | T80 |
| `maps/package-boundary.md` | none | T45, which deleted it with the links to it |

`docs_mechanism.rs` lists none of these.

## For the tasks that move them

- **T65**: a claim's key opens with its document's path (`docs/guidance/maps/buildings.md::<section>#<claim>`), so the rows of
  `docs/generated/claims-index.json` are re-keyed with their verdicts, or every claim is owed again. The fix `matches_map` prints still
  says to "size the subject to the map's footprint", against part 8 line 19, and `palette_roles` sends its reader to a `SKILL.md` that is
  gone: filed apart.
- **T80**: when a numbered rule becomes a decision, the three modal agents still need its text. `agent_sync.rs` copies it from the
  document today, so its list is pointed at the decisions' cards, or MODALS keeps the rules' text for the agents. `modals-particular.md` is
  the same case: `bundle/modal.rs` copies it whole into a particular modal's bundle, so its rules' text stays in a document too.
- **T31**: the usage guide holds the English-label, kanji and draw-order rules that this checklist only asks about; `COUNTRY_SHRINE_LAYOUT`
  takes its other half from `building-programs/part-7.md` 11 to 14, whose rows name it.
- **T32**: `ATTESTED_FORMS_ROLLED` and `ROOM_BEFORE_PACKING` have their source in the research doctrine; one decision each, not two, under the names here.

## That nothing is lost

Each table's ranges run from its file's first line to its last with no gap. This prints one line a file, and `GAP` where one is missing:

```sh
cat $(scripts/gates/l7r-gate.sh find F503/sorting/guidance-buildings/part-*.md) | awk -F'|' '
  function done() { if (f) { ("wc -l < " f) | getline n; print (bad || at < n + 0 ? "GAP " : "whole ") f, at "/" n } }
  /^## docs\//{ done(); f = substr($0, 4); at = 0; bad = 0 }
  $2 ~ /^ [0-9]+-[0-9]+ $/{ split($2, r, "-"); if (r[1] + 0 > at + 1) bad = 1; if (r[2] + 0 > at) at = r[2] + 0 }
  END{ done() }'
```

## Where each passage stands (T65, 2026-12-26)

Every row of `buildings.md` and its parts stands where its line says, under `map-data/buildings/`, a dead row deleted, but for these:

- **Section headings kept**, so that the claims tools carry each recorded check to its new key: a claim stays in the section it stood in, the
  checklist's among them, in part 8 of `drawing.md`, where its row may name another.
- **Tuning a check** (part 2, before "Building vocabulary") is in `docs/process/feature-work.md`, "Subagent-check TDD".
- **Two warnings about a check** (part 2 line 57, part 6 lines 31 and 32) are comments above `structures_on_walls` and `tubs_in_buildings`.
- **Joined to a decision that stood**: `ROOM_BEFORE_PACKING` in `ROOM_GIVEN_BEFORE_PACKING`.
- **Reasons nobody recorded** are said to be so: the two period defaults, and the one shrine of an office.
- **Asked and not yet a decision**: `MAP_LABEL_WORDS` and `NEW_MAP_AGREED_THEN_SHOWN`, which T80 writes. The checklist asks both.

## Where the pop-up rules stand (T80, 2026-12-26)

Every row of `modals.md`, its five parts and `modals-particular.md` stands under `map-data/interactive/`, by the second way "For the tasks
that move them" gives: the document keeps the numbered rules' text, which `agent_sync.rs` and `bundle/modal.rs` copy for the checks, and the
decision each row names holds the rule by name, with its numbers. But for these:

- **The parts stay parts**, the list of them cut, with `modals-particular.md` a file of its own, since each agent carries only the parts it judges by.
- **`page-moved.md`**: its rules were in `MODAL_ENTRY_DRIFT_CHECKED` and `RECORD_CHECKS_OWED_BY_WORDS` already; the file keeps the commands.
- **Dead names put right**: `compound_kinds/`, `_base.py`, `interactive/conditions.py`, "the docstring", and the rollout.
- The index `docs/guidance/maps/CLAUDE.md` is gone with its folder, its lines in `map-data/CLAUDE.md` and `docs/guidance/CLAUDE.md`.
