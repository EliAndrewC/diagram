# The map guidance sorting read, first round (T34, 2026-12-22)

Load this file when: you correct the sorting of the map guidance (T35) or read it a second time (T36).

Read by a builder that did none of the sorting, against 6d9df3a696. Nothing was corrected.

| list | verdict |
|---|---|
| `sorting/guidance-buildings.md` and its three parts (T30) | FINDINGS: 1 to 14, and its side of 21 to 25 |
| `sorting/guidance-programs.md` and its three parts (T31) | FINDINGS: 15 to 20, and its side of 21 to 25 |

**Compared**: 531 lines of sorting (299 and 232) with the 35 files they cover, each file read from first line to last. By line range, no file
has a gap in either list. A range can still say less than its passage does; findings 1, 2, 15 and 16 are of that kind.

"BP" is `docs/guidance/maps/building-programs/`, "B" is `docs/guidance/maps/buildings/`.

## The buildings list (T30)

**Something said by the passage and not by its line**

1. B `part-4.md` line 5, the office hall. The line calls the rooms, their sizes and the study's side reference. The passage has a "never" that
   changes the drawing: each room is "at its own size, never a remainder split". It also has two rolled choices, the armory's site and its end
   bay, which `armory_site` holds. Put right: a line for the sizes under `BUILDINGS_SIZED_FROM_RECORD`, and one for the rolls under
   `VARIANTS_ROLLED_FROM_SEED`, whose own row already names that check.
   - **T35**, applied: three rows, the sizes and the rolls each under its decision.
2. B `part-4.md` line 12, the practice ground. Its area is a rule of size ("size honestly at ~90-135 sqft per samurai"), asked again by the box
   at `part-9.md` line 45. The line sends the area to DRAWING as a measure, while the granary's depth on line 11 is a decision. Put right:
   the area under `BUILDINGS_SIZED_FROM_RECORD`.
   - **T35**, applied: the area is under `BUILDINGS_SIZED_FROM_RECORD`, here and at `part-9.md` line 45.

**A new place that is wrong**

3. B `part-1.md` lines 78-79, night soil and the word "burakumin". The line sends them to 0101's drawing page, "which draws from it". Neither
   that page nor its question page has the word "burakumin". The GM's `setting/castes.md` holds all of it: who handles night soil (lines 83-88)
   and the dropped word (line 92). Put right: dead, held by `setting/castes.md`; DRAWING keeps a pointer if one is wanted.
   - **T35**, applied: dead, held by `setting/castes.md`.
4. B `part-1.md` lines 56-57, the main gate faces south. It is filed under `SHEET_BUILDINGS_RING_COURTS`, whose row is about buildings round open
   courts and says nothing of a gate's bearing. Whoever writes that decision from its row would lose the rule. The passage also says "faces
   south" flatly, where its claim (line 26) and 0123's drawing page say south only where nothing else decides. Put right: name
   the rule in a decision's row, with that condition.
   - **T35**, applied: named in the row of `SHEET_BUILDINGS_RING_COURTS`, with the condition.

**An answer that does not hold: the check was opened**

5. The same gate rule has no holder. No check under `rust/mode_a/src/audit/` reads which wall the main gate is in, and no box of the checklist
   asks. Put right: a checklist question, or call it reference.
   - **T35**, applied: held by a question to add.
6. `COMPOUND_SHRINE_ONE_MODEST`: "in a corner". `one_compound_shrine` counts shrines; `shrine_tree` measures the tree from the hall. Neither
   asks where in the grounds the shrine stands, and `building-review` does not either. Put right: say the corner is asked by a question, and add it.
   - **T35**, applied: the corner is held by a question to add.
7. `TREES_ON_OPEN_GROUND`: B `part-7.md` line 43 says no tree stands on a way or a caption. `trees_overlap` asks of buildings, furniture, walls,
   dividers, fences, glyphs and tubs (`things_under_a_tree`, `rust/mode_a/src/audit/shared.rs`). It has no way and no caption. Put right: name
   what holds those two.
   - **T35**, applied: a caption by the placer that seats it, which counts a drawn circle as ink; a way by a question to add.
8. `BUILDINGS_TAKE_RECORDED_FORM`: servants are never lodged behind the house (B `part-6.md` lines 63-64). Its holder, `building-review`, tells
   its reader the opposite: it lists "servants' or duty-watch quarters" among what filled the shady rear. Put right: T35 records that the
   agent's sentence must change when the decision is written; until then the review does not hold this rule.
   - **T35**, applied: the row says the review does not hold it, and that `building-review` line 70 changes when the decision is written.
9. `VARIANTS_ROLLED_FROM_SEED`: held by "CHECKLIST for the rest". The checklist's one mention of knobs (B `part-9.md` line 49) asks that their
   settings are written down, not that they were rolled. For `PERIOD_DEFAULTS_EDO_SENGOKU` the list says "a question to add"; it should say so here.
   - **T35**, applied: "a question to add".

**One decision that holds two choices**

10. `BUILDING_TYPE_DECLARED_ONCE` takes B `part-2.md` lines 16-17: one reviewer for every type, never a new agent. That is a choice about agents.
    It can be broken with every declaration in order, and none of the three holders named would show it. Put right: a decision of its own if
    something can hold it, else reference beside the agent.
   - **T35**, applied: reference, since nothing can hold it, with a line in the agent's file.

**Marks and counts**

11. The GM is given as the source of `STRUCTURES_ABUT_WALLS` ("GM rule, 2026-07-24", B `part-2.md` line 57) with no record named.
    `docs/gm-rulings/` and the features' `request.md` files have nothing under that date. The programs list keeps a table of such
    passages; this one has none. Put right: the same table, for every "GM" in these files with no record beside it.
   - **T35**, applied: a table of three passages; the other mentions name their record or say that none exists.
12. The roll written as a Python expression is marked `STALE` in the programs list (BP `part-8.md` line 18). The same expression stands unmarked
    at B `part-5.md` lines 31 and 55 and `part-7.md` line 34. `rust/mode_a/src/compound/roll.rs` reproduces that roll and quotes the
    expression, so the two lists need one answer: stale, or the exact definition of the roll.
   - **T35**, applied: the exact definition of the roll in both lists, not stale; `STALE` is gone from the programs list.
13. The head says 135 decisions and 122 reference. Counted from the rows: 134 and 123, with 8 that exist and 34 dead, which is 299.
   - **T35**, applied: counted again by script after every change: 305 rows, 139, 8, 123 and 35.
14. The three modal decisions that share the agents' text need no change, but T80's note should also name `modals-particular.md`:
    `bundle/modal.rs` copies it whole into a particular modal's bundle, so its rules' text must stay in a document too.
   - **T35**, applied: T80's note names it.

## The programs list (T31)

**A rule filed as reference**

15. The composition rules of both programs, BP `part-3.md` lines 12 to 22 and `part-7.md` lines 11 to 20, are all reference but line 10. FR-020 does
    name building programs as reference, and the figures and rooms are. These lines also carry rules the buildings list calls decisions, with the same
    checks:

    | BP line | the buildings list's decision |
    |---|---|
    | `part-3.md` 13 | `DOORS_SHOW_THE_WAY_IN` |
    | `part-3.md` 14, 21-22 | `SHEET_BUILDINGS_RING_COURTS` |
    | `part-3.md` 16 | `BUILDINGS_SIZED_FROM_RECORD`, `KITCHEN_GARDENS_GET_SUN` |
    | `part-3.md` 17 | `COMPOUND_SHRINE_ONE_MODEST` |
    | `part-3.md` 18 | `PRIVIES_BY_ZONE`, `FIRE_TUBS_AT_ENTRANCES` |
    | `part-7.md` 11, 13, 14 | `COUNTRY_SHRINE_LAYOUT` |
    | the rolled knobs: `part-5.md` 15; `part-8.md` 13, 17, 18-19 | `VARIANTS_ROLLED_FROM_SEED` |

    As the lists stand, one rule is a decision in one document and reference in the other, and would be written twice. Put right: the program keeps
    what is its own type's, and each line names the decision that holds its rule.
   - **T35**, applied: each such line has two rows, the rule under the other list's decision and the type's own part as reference. The same was done for lines the table leaves out: `part-3.md` 12, 15 and 20, `part-7.md` 17 and 19-20.
16. The buildings list says `COUNTRY_SHRINE_LAYOUT` is "one with T31's list" and "takes its other half from `building-programs`". The programs list
    has no such decision and gives those lines no letter, so the other half has nowhere to come from. Put right with 15.
   - **T35**, applied: `part-7.md` 11, 13 and 14 name `COUNTRY_SHRINE_LAYOUT`.

**Something lost, or said to stand where it does not**

17. `usage/part-1.md` line 21: the line says the figures for the well and the notice board are on the drawing pages of 0196 and 0190. 0190's page says
    the board becomes a larger marker at village and city scale. It does not give the figure, 11 px on the long axis with the proportions kept,
    and no other page or code found has it. Put right: the figure goes to 0190's drawing page as the passage moves.
   - **T35**, applied: the figure goes to 0190's drawing page.
18. `migration-plan/part-1.md` lines 66-73: the line covers "written once and never made again". The passage also says how a hand edit to an exhibit is made,
    to the copies on disk and the tracked manifest together. Lines 48-52 also ask that a defect left unrepaired be written in the map's notes, which
    their line omits. Put right: both named under decision D.
   - **T35**, applied: both named under D.

**Marks**

19. BP `part-5.md` line 5 names `interactive/compound_kinds/`, which is gone (`rust/gate/crates/registry/src/kinds.rs`). The line marks the mode words
    and not this. The words come from `types.json`, line 29, so they are corrected there. Put right: `STALE`.
   - **T35**, applied: `STALE`, corrected in `types.json`.
20. BP `part-8.md` line 17 cites an answer of the GM's of 2026-09-28 and says itself that it is "in no record of the GM's words". The list's
    table of such passages omits it. `specs/279-shrine-grove-shape/request.md` has his words of that date, but not this answer. Put right: add it.
   - **T35**, applied: added to the table.

## Two decisions that are one, across the lists

The programs list left these to this reading. T35 gives each pair one name.

21. **Label words**: T31's B, `MAP_LABEL_WORDS`, and T30's `SHEET_LABELS_SAY_UNSEEN`. B cites the checklist's line 28 (no self-evident label) as its
    holder, and T30 gives that line to its own decision. B's "notes for the unusual alone" and T30's note box for "what is unique" are the same
    rule. Put right: which words are used is B; whether a label is there at all is T30's; line 28 and the notes go to the second.
   - **T35**, applied: line 28 and the notes are `SHEET_LABELS_SAY_UNSEEN`'s; the words are `MAP_LABEL_WORDS`'s.
22. **What the record supports**: T31's H, `DRAWN_AS_THE_RECORD_SUPPORTS`, is the general rule of which T30's `BUILDINGS_TAKE_RECORDED_FORM` is the case of
    buildings. H's second half, no form known only from modern times, is the research list's `PREMODERN_FORMS_ONLY`. Put right: the half
    goes to that decision, and the other two become one or state their border.
   - **T35**, applied: the second half goes to `PREMODERN_FORMS_ONLY`; the other two keep their names, their border written in both lists.
23. **Rolled forms**: T30's `VARIANTS_ROLLED_FROM_SEED` and the research list's `ATTESTED_FORMS_ROLLED` are one choice under two names. T30 foresaw it.
   - **T35**, applied: one name, `ATTESTED_FORMS_ROLLED`.
24. **Tests and placers**: T31's K, `DEFECT_GETS_A_TEST`, takes `migration-plan/part-1.md` lines 200-202, "prove it fires", which is the engine list's
    `CHECK_PROVEN_TO_FIRE`. K's "a test of the placer that made it" and the engine list's `MAP_RULE_KEPT_BY_ITS_PLACER` need a border.
    T31's L, `PLACEMENT_HAS_ONE_GEOMETRY`, meets `GAPS_MEASURED_FROM_FOOTPRINTS` over a center tested against a footprint. And
    `migration-plan/part-2.md` lines 24-26, left without a name, is `ONE_MAP_PROVEN_BEFORE_MANY`.
   - **T35**, applied: lines 200-202 to `CHECK_PROVEN_TO_FIRE`, 189-193 to `MAP_RULE_KEPT_BY_ITS_PLACER`, 194-196 to `GAPS_MEASURED_FROM_FOOTPRINTS`; L keeps the rest as `PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS`; K's border is written; `part-2.md` 24-26 is named.
25. **Agreeing a map with the GM**: T31's J, `NEW_MAP_AGREED_THEN_SHOWN`, names the checklist's lines 25 and 48 as its holders. T30 files both as reference and
    names no decision. Put right: T30's two lines name J.
   - **T35**, applied: both lines name J.

Three pairs are already one name, or need only that: `MAPS_DRAWN_TRUE_SIZE`, `BUILDING_TYPE_DECLARED_ONCE` and `LEGACY_MAPS_FROZEN` agree in
every list, and `ROOM_BEFORE_PACKING` agrees between T30 and the research list.

## Counted

| kind of finding (the brief's numbers) | findings | count |
|---|---|---|
| 1, lost or covered by fewer words | 17, 18 | 2 |
| 2, a rule filed as reference | 1, 2, 15 | 3 |
| 3, a fact dressed as a decision | none | 0 |
| 4, two that are one, or one that is two | 10, 16, 21 to 25 | 7 |
| 5, an answer that does not hold | 5 to 9 | 5 |
| 6, dead and still there | none | 0 |
| 7, at odds with a ruling and not marked | none | 0 |
| 8, a place nobody would look | 3, 4 | 2 |
| marks, notes and counts | 11 to 14, 19, 20 | 6 |

## Opened, and found as the lists say

- All 38 checks the buildings list names are in `rust/mode_a/src/audit/registry.rs`, which holds 44, as it says.
- Gone: `tests/test_building_types.py`, `compound_kinds/`, `interactive/conditions.py`, `l7r/diagram/compound.py`, `l7r/diagram/labels/`.
  There: the three red fixtures named.
- The census fails a sheet with untagged ink (`sheet/hand.rs`), and a caption that names nothing stops the render (`caption_place.rs`).
- The word bands and barred phrases are in `bundle/modal.rs`; the older maps are refused in `registry/src/about.rs`.
- `spec.rs` refuses water not within 90 degrees of the land's fall. 0001's drawing page has the 4 px line floor, 0148's the towers' spacings, and
  0054's the river at a mountain's foot.
- `settlement-review` lists the four duties of decision G. The process decisions named exist, and those said to wait are not converted.
