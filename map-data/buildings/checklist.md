# The building sheet's checklist

Load this file when: you draw a compound or building plan, before you call it done, or you review one. A settlement map follows its own
questions: [`map-work-checklist.md`](../../docs/process/map-work-checklist.md), "A new map".

Each question names the decision it holds; `make process-rule RULES="<IDENT>.<rule>"` prints the rule with its reason. The measures are in
[`drawing.md`](drawing.md).

## Before you draw

- [ ] Was the idea talked through with the GM, and its scope agreed?
  <!-- PROCESS: NEW_MAP_AGREED_THEN_SHOWN.talked_through -->
- [ ] Are its sizes taken from the setting's files (samurai counts, roles, footprints) and the record's bands?
  <!-- PROCESS: BUILDINGS_SIZED_FROM_RECORD.size_rederived -->
- [ ] Where the record gives two forms, was one rolled from the seed, and is the roll in the notes? A form picked by hand is not a roll.
  <!-- PROCESS: ATTESTED_FORMS_ROLLED.rolled_from_seed -->
  <!-- PROCESS: ATTESTED_FORMS_ROLLED.roll_recorded -->
- [ ] Does each feature follow its period: the civil ones Edo, the military ones Sengoku, but for the setting's own differences?
  <!-- PROCESS: PERIOD_DEFAULTS_EDO_SENGOKU.civil_edo -->
  <!-- PROCESS: PERIOD_DEFAULTS_EDO_SENGOKU.military_sengoku -->
  <!-- PROCESS: PERIOD_DEFAULTS_EDO_SENGOKU.setting_kept -->

## Words and frame

- [ ] Are labels in English, with Japanese kept for names? Does any kanji pass its triangle of kanji, romaji and meaning?
  <!-- PROCESS: MAP_LABEL_WORDS.english_nouns -->
  <!-- PROCESS: MAP_LABEL_WORDS.kanji_triangle -->
- [ ] Does every label say what the drawing cannot, and say it truly? A gate or an entrance carries none, a road has no "to the town", and a mark that repeats is labeled once. Keep a label for what is special, a threshold-stone checkpoint and not a plain gate.
  <!-- PROCESS: SHEET_LABELS_SAY_UNSEEN.no_always_true -->
  <!-- PROCESS: SHEET_LABELS_SAY_UNSEEN.label_true -->
  <!-- PROCESS: SHEET_LABELS_SAY_UNSEEN.repeated_mark_once -->
- [ ] Is the title block just above the compound, title and subtitle alone, with no summary line?
  <!-- PROCESS: SHEET_LABELS_SAY_UNSEEN.no_summary -->
- [ ] Is there no key, compass or staffing box? The only boxes are the scale bar and a short note on what is unique to this place, such as Ubame's, that its east wall is the border; its text fits inside it.
  <!-- PROCESS: SHEET_LABELS_SAY_UNSEEN.no_furniture -->
- [ ] Is the frame tight to the ink, with a border of 15-25 px, and does each road that leaves run off its edge?
  <!-- PROCESS: SHEET_FRAMED_TO_INK.cropped_to_ink -->
  <!-- PROCESS: SHEET_FRAMED_TO_INK.road_runs_off -->
  <!-- PROCESS: SHEET_FRAMED_TO_INK.surroundings_empty -->
- [ ] Is the scale bar there, and was each new feature checked in real feet (3 px = 1 ft)?
  <!-- PROCESS: SHEET_LABELS_SAY_UNSEEN.scale_bar -->
- [ ] On a sheet drawn by hand, does each caption say what it names, with no position and no leader written, and did the render seat them all?
  <!-- PROCESS: CAPTIONS_PLACED_BY_ONE_PLACER.declared -->
  <!-- PROCESS: CAPTIONS_PLACED_BY_ONE_PLACER.placer_seats -->
  <!-- PROCESS: CAPTIONS_PLACED_BY_ONE_PLACER.nothing_named_stops -->
- [ ] Does each building have its role's color, and is each fixture drawn as seen from above, an arch and a well's gear among them?
  <!-- PROCESS: SHEET_PALETTE_BY_ROLE.role_colors -->
  <!-- PROCESS: GLYPHS_DRAWN_IN_PLAN.arch_in_plan -->
  <!-- PROCESS: GLYPHS_DRAWN_IN_PLAN.gear_over_curb -->

## The plan

- [ ] Is the main gate in the south wall, or what else decided its side?
  <!-- PROCESS: SHEET_BUILDINGS_RING_COURTS.gate_faces_south -->
- [ ] Do the buildings stand at the edges round named courts, the office in front and the household behind? Read `make pack-audit`: coverage about 30-42%, the largest empty rectangles, and each region's density. A large one that is no named court is slack. Give each empty ground you keep a size (a loading apron 15-20 ft), and close loose gaps to 6-8 ft (a kura's 6-10) by joining buildings and not by a smaller wall. A wall moves in only where a house at the record's size leaves coverage under the band and nothing else can close it, with the deviation recorded.
  <!-- PROCESS: SHEET_BUILDINGS_RING_COURTS.edges_then_courts -->
  <!-- PROCESS: SHEET_BUILDINGS_RING_COURTS.courts_named -->
  <!-- PROCESS: SHEET_BUILDINGS_RING_COURTS.office_in_front -->
  <!-- PROCESS: SHEET_BUILDINGS_RING_COURTS.hall_backs_divider -->
  <!-- PROCESS: SHEET_BUILDINGS_RING_COURTS.wall_moves_last -->
- [ ] Is the rear filled with stores and service rooms, named as a yard, or narrowed to an alley, with nothing but stores in a second row?
  <!-- PROCESS: SHEET_BUILDINGS_RING_COURTS.rear_used -->
  <!-- PROCESS: SHEET_BUILDINGS_RING_COURTS.stores_alone_behind -->
- [ ] Does a guest's door open on a court or garden, and a service door on work space? Does every lodging block show its door?
  <!-- PROCESS: DOORS_SHOW_THE_WAY_IN.right_ground -->
  <!-- PROCESS: DOORS_SHOW_THE_WAY_IN.lodging_has_door -->
  <!-- PROCESS: DOORS_SHOW_THE_WAY_IN.door_in_its_wall -->
- [ ] Is the order of sizes right? Of the halls the office hall is largest, then the residence, then the rowhouse. The residence is the largest dwelling: no kitchen, bath or shrine hall is larger, and the kitchen is a fraction of it. The stable and the cell are smaller than the barracks, and the records store and small stores than the rowhouse. A granary ranks by the rice its office holds, so one that keeps the county's rice may be the largest of all.
  <!-- PROCESS: BUILDINGS_SIZED_FROM_RECORD.order_of_sizes -->
  <!-- PROCESS: BUILDINGS_SIZED_FROM_RECORD.own_size -->
- [ ] Is the magistrate's house at the record's size, about 49 tsubo with its kitchen, bath and corridor, up to about 2,400 sq ft for a richer posting? A larger one is a deviation, with its reason in the notes and in the sheet's `Research:` comment, as Ochiba's and Ubame's are (the GM's ruling of 2026-10-26, F433/request.md).
  <!-- PROCESS: BUILDINGS_SIZED_FROM_RECORD.house_at_record -->
- [ ] Does each building take the form the record gives its use, the practice ground open and no dojo but as a recorded particular of the resident?
  <!-- PROCESS: BUILDINGS_TAKE_RECORDED_FORM.house_forms -->
  <!-- PROCESS: BUILDINGS_TAKE_RECORDED_FORM.service_rooms_in_house -->
  <!-- PROCESS: BUILDINGS_TAKE_RECORDED_FORM.servants_at_street -->
  <!-- PROCESS: BUILDINGS_TAKE_RECORDED_FORM.office_forms -->
  <!-- PROCESS: BUILDINGS_TAKE_RECORDED_FORM.rowhouse_barracks -->
  <!-- PROCESS: BUILDINGS_TAKE_RECORDED_FORM.granary_office_side -->
  <!-- PROCESS: BUILDINGS_TAKE_RECORDED_FORM.no_dojo -->
  <!-- PROCESS: BUILDINGS_TAKE_RECORDED_FORM.no_wards -->
  <!-- PROCESS: DRAWN_AS_THE_RECORD_SUPPORTS.narrowest_reading -->
  <!-- PROCESS: DRAWN_AS_THE_RECORD_SUPPORTS.gm_departs -->
  <!-- PROCESS: DRAWN_AS_THE_RECORD_SUPPORTS.review_never_pushes -->
- [ ] Is the practice ground beside the watch's lodging, with its rack and posts, at 90-135 sq ft for each samurai who drills?

## Gates and walls

- [ ] Does nothing stand in a gateway (`make pack-audit`, PASSAGE), and can a cart get from the gates to the granary and the stables?
  <!-- PROCESS: GATEWAYS_KEPT_OPEN.passage_clear -->
  <!-- PROCESS: GATEWAYS_KEPT_OPEN.cart_way_open -->
- [ ] Is every opening as wide in ink as its comment says (`make pack-audit`, GATE OPENINGS), no wider than its passage, no narrower than 5 ft, the main gate widest, and no road ending at a gate wider than the gate?
  <!-- PROCESS: GATEWAYS_KEPT_OPEN.width_by_ink -->
  <!-- PROCESS: GATEWAYS_KEPT_OPEN.opening_as_passage -->
  <!-- PROCESS: GATEWAYS_KEPT_OPEN.least_width -->
  <!-- PROCESS: GATEWAYS_KEPT_OPEN.road_no_wider -->
- [ ] Does no building, porch, shed, privy or curb stand in a wall (`make pack-audit`, STRUCTURE/WALL)?
  <!-- PROCESS: STRUCTURES_ABUT_WALLS.clear_of_face -->
  <!-- PROCESS: STRUCTURES_ABUT_WALLS.wall_broken_round -->

## Water, waste and planting

- [ ] Is there about one privy to a zone, three or four in all, the house's two built onto it, and each pit toward a service edge?
  <!-- PROCESS: PRIVIES_BY_ZONE.counted_by_zone -->
  <!-- PROCESS: PRIVIES_BY_ZONE.house_keeps_two -->
  <!-- PROCESS: PRIVIES_BY_ZONE.pit_to_service_edge -->
- [ ] Are the fire-water tubs, about 8-12, spread over the wooden buildings, two at the kitchen, each beside a door and against the wall with no part in the footprint, and none at the plaster kura?
  <!-- PROCESS: FIRE_TUBS_AT_ENTRANCES.one_a_building -->
  <!-- PROCESS: FIRE_TUBS_AT_ENTRANCES.beside_door -->
  <!-- PROCESS: FIRE_TUBS_AT_ENTRANCES.against_wall -->
  <!-- PROCESS: FIRE_TUBS_AT_ENTRANCES.outside_footprint -->
  <!-- PROCESS: FIRE_TUBS_AT_ENTRANCES.none_at_kura -->
- [ ] Does each kitchen garden get six hours of sun?
  <!-- PROCESS: KITCHEN_GARDENS_GET_SUN.six_hours -->
- [ ] Does every crown stand on open ground, over no building, wall, well, tub or caption, and over no way?
  <!-- PROCESS: TREES_ON_OPEN_GROUND.nothing_under_crown -->
  <!-- PROCESS: TREES_ON_OPEN_GROUND.crowns_may_overlap -->
- [ ] Is there one small shrine for the office's compound, in a corner of its grounds, beside one tree?
  <!-- PROCESS: COMPOUND_SHRINE_ONE_MODEST.one_shrine -->
  <!-- PROCESS: COMPOUND_SHRINE_ONE_MODEST.in_a_corner -->
  <!-- PROCESS: COMPOUND_SHRINE_ONE_MODEST.one_tree -->
- [ ] At a country shrine: arch, hall and sanctuary on one line, no fence, and the hall's end toward the arch?
  <!-- PROCESS: COUNTRY_SHRINE_LAYOUT.one_axis -->
  <!-- PROCESS: COUNTRY_SHRINE_LAYOUT.no_fence -->
  <!-- PROCESS: COUNTRY_SHRINE_LAYOUT.hall_at_the_end -->
- [ ] Where a settlement map draws this place, does the sheet show what the map shows, at the record's size?
  <!-- PROCESS: SHEET_FOLLOWS_ITS_MAP.shows_what_map_shows -->
  <!-- PROCESS: SHEET_FOLLOWS_ITS_MAP.size_is_records -->

## The files and the reviews

- [ ] Does every drawn element carry its kind (`data-kind`, a label in its feature's group, `data-kind="-"` on the background, the title and the scale bar), the precinct one rect to a court, meeting at the divider? A new kind is an entry in `rust/gate/crates/registry/src/kinds.rs`'s `SHEET` and its file under `map-data/interactive/assets/modals/sheet/`. Open `<name>.html` and click the new thing once.
  <!-- PROCESS: DRAWN_INK_HAS_A_KIND.mark_tagged -->
- [ ] Are the notes written, `pool/<tier>/<map>/<map>.notes.md`: every knob, the particulars, what is odd on purpose?
  <!-- PROCESS: SHEET_NOTES_HOLD_INTENT.every_knob -->
  <!-- PROCESS: SHEET_NOTES_HOLD_INTENT.oddities_named -->
  <!-- PROCESS: SHEET_NOTES_HOLD_INTENT.written_before_review -->
- [ ] Are the `.svg`, `.png`, `.html` and `.notes.md` all saved, and does each named feature read at 2400 px?
- [ ] Did you look at the picture yourself, before anyone else?
- [ ] Has `building-review` passed the sheet on its occasion, two rounds at most, each overrule in the Review log?
  <!-- PROCESS: REVIEW_OWED_ON_OCCASION.change_detected -->
- [ ] Has `size-audit` measured each sized kind new to the pool, or a declared `new-program:`'s items, against evidence of its own?
  <!-- PROCESS: REVIEW_OWED_ON_OCCASION.change_detected -->
- [ ] Was the GM offered a review of its history?
