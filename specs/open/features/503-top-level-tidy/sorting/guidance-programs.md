# The map guidance sorted: building programs, usage, migration plan (T31)

Load this file when: you judge, correct or carry out the sorting of `docs/guidance/maps/building-programs.md`, `usage.md`,
`migration-plan.md` and their twelve parts. Read on 2026-12-22 at ff944482cf. Nothing has moved.

The lines are in three files, each covering its sources from first line to last:

- [`guidance-programs/programs.md`](guidance-programs/programs.md): `building-programs.md` and its eight parts
- [`guidance-programs/usage.md`](guidance-programs/usage.md): `usage.md` and its two parts
- [`guidance-programs/migration-plan.md`](guidance-programs/migration-plan.md): `migration-plan.md` and its two parts

They hold 252 lines: 134 reference, 77 decision, 41 dead. Corrected by T35 on the findings of
[`readings/guidance-b-1.md`](../readings/guidance-b-1.md), and by T36 on those of [`readings/guidance-2.md`](../readings/guidance-2.md). The ranges were set against each source file by a script, and every one of the
fifteen files is covered with no gap.

## How to read a line

- **Lines**: the range in the source file its section names. A range takes in the blank lines around its passage.
- **Kind**: `decision`, `reference` or `dead` (FR-020). A decision's line names its letter in the table below, where the three
  questions are answered once for all the lines that share it, or by name a decision that another list answers.
- **Marks**: `RULING` - at odds with a ruling of the GM's; `MODE` - worded by a mode; `WAITS` - joins a decision still to be
  converted; `STALE` - says something the tree does not bear out, corrected as it moves.
- A header line a split wrote ("Part 3 of ...") is dead: the new file has its own.

## The decisions

Every name but T28's is proposed. "Maps" is the mark T28 defines; without it a decision is about the tooling.

| | decision | could it have gone otherwise? | what is wrong when it is broken | what holds it |
|---|---|---|---|---|
| A | `MAPS_DRAWN_TRUE_SIZE` (T28 writes it), maps. One round scale for each kind of map; every footprint at its true size; two exceptions, the line floor and the location marker | yes: glyphs were once drawn at about twice their size | a reader measures a false distance, and one thing looks bigger than another that it is not | checks `scale_bar_present` and `size_bands` on a building sheet; for the rest the reviewers' question T28 adds, and its citations in code |
| B | `MAP_LABEL_WORDS`, maps. Which words a map carries: English for common nouns and Japanese for names, kanji that pass the triangle, only Imperial roads named, terms that mean what they say. Whether a label or a note is there at all is T30's `SHEET_LABELS_SAY_UNSEEN` | yes: Japanese nouns throughout, every road named | a label tells the reader something false ("tithe" for a third) or nothing | checklist questions; two stand already in `buildings/part-9.md`, lines 27 and 29, which T30 sorts |
| C | `WATER_FLOW_SETTLED_FIRST`, maps. The bearing of the water and the fall of the land are settled before anything is placed, each declared for itself; water never climbs | yes: take one from the other, or draw the water last | tanneries, drains and moats stand on the wrong side of the settlement, or water runs uphill | code: `rust/phases/src/driver/spec.rs` refuses a flow not within 90 degrees of the fall. A tier with no generator: a checklist question |
| D | `LEGACY_MAPS_FROZEN`, maps. A hand-drawn settlement map is never redrawn, rechecked or repaired; a new rule goes into the generator; a converted map's folder moves to the live tree | yes: fix each old map by hand, as was done until 2026-08-13 | hours go to maps being replaced, or the only copy of an exhibit is overwritten | code: `rust/gate/crates/pool/src/walk.rs` classes it frozen and `make map` answers `FROZEN` |
| E | `GENERATOR_PROVEN_ON_UNSEEN_SEEDS`, maps. A kind of map is converted when a run of seeds passes, and a second run nobody tuned on passes too; its spec asks only what a person knows | yes: accept hand-picked cases, as once happened | the generator fits the seeds it was tuned on and fails on the next map (24 of 24 fell to 19) | a checklist question at a conversion's close, answered by two `make cohort` runs; no check asks it today |
| F | `TIERS_SHARE_ONE_STAGE`, maps. A stage two tiers need is moved to a shared crate, never copied; the shared crate assumes no tier and calls none | yes: copy it, or grow the hamlet generator into a village one | two tiers drift apart unseen until their maps disagree | a checklist question on a new tier's plan, and a citation in `rust/phases/src/lib.rs`. The import test that held it went with the Python |
| G | `TIER_OWES_PLACEMENT_RULES`, maps. What no review judges any more, the generator of towns and cities guarantees: outcast quarters, status zoning, the border rule, the Imperial road's caption | yes: a reviewer judged them until 2026-10-01 | a town is drawn with its outcast quarter or its rank order wrong, and nobody looks | the `settlement-review` agent's item 4, on a new tier, lists the four and calls a missing one an error |
| H | `DRAWN_AS_THE_RECORD_SUPPORTS`, maps. A drawing follows the narrowest reading the sources support unless the GM says otherwise. Which form a building has where the record gives one is T30's `BUILDINGS_TAKE_RECORDED_FORM`; no form known only from modern times is T32's `PREMODERN_FORMS_ONLY` | yes: draw what looks fuller, or copy the old exhibits | the map claims a past the sources do not give | `building-review`'s question "Realistic unless the GM says otherwise", and the claims check on the code |
| I | `BUILDING_TYPE_DECLARED_ONCE`, maps. What a type of building requires is stated in `types.json` alone; the tables are written from it | yes: a table by hand beside the check's own list | the page and the check require different things | `make building-programs CHECK=1`, in `make quick`; `program_complete` reads the same file |
| J | `NEW_MAP_AGREED_THEN_SHOWN`, maps. A new map is talked through and its idea chosen by the GM before it is drawn, and its picture is looked at by its author before he is told it is ready | yes: draw first and ask after | hours go into a layout he did not want, or he is the first to see a missing label | checklist questions; `buildings/part-9.md`, lines 25 and 48, ask both of a building sheet |
| K | `DEFECT_GETS_A_TEST`, tooling. A defect found on a map is owed a test; only what needs judgment goes to a reviewer. Where the test and the rule live is T29's `MAP_RULE_KEPT_BY_ITS_PLACER`, and that a check is shown to fire is T29's `CHECK_PROVEN_TO_FIRE`. That a defect is fixed where it is found, with its test, is `DEFECTS_FIXED_WHERE_FOUND.fixed_here`; K's alone is that the test stays, and that only what needs judgment goes to a reviewer | yes: fix the map and go on | the same defect comes back on the next map | a checklist question at a fix's hand-in; the builder rules ask it of a bug's fix |
| L | `PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS`, maps. A place that follows from another thing is computed from it as the map is drawn. What is measured is T29's `GAPS_MEASURED_FROM_FOOTPRINTS`; one predicate for placer and check is its `MAP_RULE_KEPT_BY_ITS_PLACER` | yes: pin the coordinate | a place goes false when its neighbor moves | a checklist question on a new placement rule |

- **Shared with the other sortings.** D with `docs/guidance/engine/pool.md`, L with `docs/guidance/engine/placement/` (both T29's);
  B, H, I and J with `docs/guidance/maps/buildings/` (T30's); H with the research guidance (T32's); K with the ruling "FIX DEFECTS
  WHERE YOU FIND THEM" (T27's). 
  T35 gave each pair one name, or wrote its border in the row above.
- **Decisions that stand already** and take a line here: `REVIEW_OWED_ON_OCCASION` and `COVERAGE_FLOOR_FULL`, both converted.
- **Still to be converted, so their lines wait**: `GATE_TIME_ATTRIBUTED`, `TARGET_TIME_RATCHETED`, `TOOL_CALLS_BATCHED` and
  `RESEARCH_CLAIMS_CHECKED`.

## Why a building program is reference

FR-020 names building programs as reference, and the reading bears it out. A composition rule or a knob of a program says what one kind
of building was, on the evidence of the research page its claim names. What was chosen is recorded there with its label: accurate,
deviation, convention or guess. `RESEARCH_CLAIMS_CHECKED` holds the claim, and a check in `rust/mode_a/src/audit/registry.rs` holds many
of the drawings. What reaches past one building is a decision: the
declaration (I), realism (H), and each composition rule or rolled knob that the buildings list or the research list already calls one. Such a line
has two rows in [`programs.md`](guidance-programs/programs.md): the rule, under that decision's name and written there once, and what is this
type's own, which stays reference and names the decision.

## Passages at odds with a ruling

| where | what it says | the ruling |
|---|---|---|
| `usage/part-1.md` 5 | the heading "roughly to scale" | true size, 2026-07-21 (`docs/gm-rulings/part-1.md`, first entry) |
| `usage/part-1.md` 23-24 | "reads roughly twice as large", "Relative sizes ... stay proportional" | the same: a size is true, not in proportion |
| `usage/part-1.md` 28 | "Not literally 1px = 1 shaku" settles ties and rounds awkward numbers | the same: a size is not rounded for convenience |
| `usage/part-1.md` 59 | the test written "FIRST, see it fire RED" | 494 T94, 2026-12-19: tests are written and run with the code; first only for a fault nobody has seen happen |
| `migration-plan/part-2.md` 36-64 | an order of work that starts at once | 2026-11-21, `rust/parked/CLAUDE.md`: no parked stage is resumed until the session has talked with the GM |
| `migration-plan/part-2.md` 103-105 | the vocabulary's "Mode A / Mode B" | 2026-12-22, 10:37 (FR-017): the words are used instead |

## Words given to the GM with no record named beside them

A decision's `history.md` must name where his words stand. These passages name no place, and a search of `docs/gm-rulings/` and the
features' request files by date, or by their words where the date is loose, found none. Whoever moves them looks once more, and otherwise writes them as this project's rule:
`usage/part-1.md` 23 (2026-07-22), 44 (2026-07-24), 59 (2026-07-21) and 90 (2026-07); `migration-plan/part-1.md` 53 and 67 (2026-08-16);
`migration-plan/part-2.md` 7 (undated), 15 (2026-08-15) and 66 (2026-08-17);
`building-programs/part-8.md` 17 (2026-09-28, feature 279's hand-back, which the passage itself says is in no record of his words). The trade of 2026-08-13 does have its record:
`docs/gm-rulings/part-3.md`, "New rules land in the scripted path first".

## The programs that name these files

No file of the three groups is free of them, so none is T45's: `building-programs` is T65's, `usage` and `migration-plan` are T80's.

| file | named by path in a string | reached by a walk |
|---|---|---|
| `building-programs.md` and its parts | `rust/mode_a/src/programs.rs` (reads and writes them), `rust/mode_a/Cargo.toml`; in `rust/gate/crates/`: `claims/src/claims/units.rs`, `claims/src/claims/report.rs`, `cohort/src/push.rs`, `checks/src/checks/gm_attributions.rs`; the agents `building-review` and `size-audit` | `core/src/split_doc.rs` reads the parts from the head; `md_links.rs` walks all of `docs/` and `pool/` |
| `usage.md` and its parts | `checks/src/checks/documents/docs_mechanism.rs` (`OPERATIVE`) | the same check then reads every part beside it; `md_links.rs` |
| `migration-plan.md` and its parts | the same list; the agent `settlement-review` | the same two |

Three things to know before the programs move:

- **149 keys of `docs/generated/claims-index.json`** open with the path of `building-programs.md`, 74 for the manor and 75 for the
  shrine. A new path owes all of them a check again unless they are carried.
- **The two headings are named in code** (`PROCEDURES` in `claims/src/claims/units.rs`, `program` in `types.json`), so they keep their words.
- **Out of `docs/` and `pool/`, a file leaves the dead-link check**: `md_links.rs` needs the new folder in its `TREES`.

## Where the building programs stand (T65, 2026-12-26)

Every row of `building-programs.md` and its parts stands in `map-data/buildings/programs/magistracies.md` or `country-shrines.md`, named by
the tier's folder so that `types.json` gives the path; the head's words on a type declared once are in `BUILDING_TYPE_DECLARED_ONCE`, and its
list of planned types in the folder's `CLAUDE.md`. `DRAWN_AS_THE_RECORD_SUPPORTS` (H) was written here, its source being this file.

## Where the usage guide and the migration plan stand (T80, 2026-12-26)

Every row stands where its line says, the dead rows deleted, but for these:

- **ENGINE** is `map-data/CLAUDE.md`, "Drawing a map"; **STATUS** is `pool/CONVERSION.md`, which holds the **TIERS** rows too, naming each tier's
  feature; the nine exhibits are in `pool/legacy/CLAUDE.md`; the questions are 18 to 24 of `docs/process/map-work-checklist.md`.
- **Written**: B, C, E, F, G, J and L, under their proposed names.
- **Joined**: K in `MAP_RULE_KEPT_BY_ITS_PLACER.judgment_to_reviewer`, its other half being there and in `DEFECTS_FIXED_WHERE_FOUND.fixed_here`;
  a time's parts in `GATE_TIME_ATTRIBUTED.parts_with_total`; the costs that grow in `TARGET_TIME_RATCHETED`'s reasons; the smallest thing first
  in `ONE_MAP_PROVEN_BEFORE_MANY.one_map_first`, and work batched in `TOOL_CALLS_BATCHED`, both there already.
- **No research page was edited.** 0001 and 0054 have the scales, their reasons and the river along a range already. The notice board's 11 px,
  meant for 0190, is in `pool/CONVERSION.md`: no engine draws it, and the page says that a larger marker stands there.
- **For T32's list**: the rule on forms known only from modern times is `PREMODERN_FORMS_ONLY`'s, S1900's to write; `pool/CONVERSION.md` keeps the
  warning and names its feature, 280.
- **Words given to the GM**: the two of 2026-08-15 are in `rulings-2026-08-15.md`. For the others no record was found; a decision that rests on
  one says so.
