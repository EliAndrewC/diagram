# The map guidance sorted: building programs, usage, migration plan (T31)

Load this file when: you judge, correct or carry out the sorting of `docs/guidance/maps/building-programs.md`, `usage.md`,
`migration-plan.md` and their twelve parts. Read on 2026-12-22 at ff944482cf. Nothing has moved.

The lines are in three files, each covering its sources from first line to last:

- [`guidance-programs/programs.md`](guidance-programs/programs.md): `building-programs.md` and its eight parts
- [`guidance-programs/usage.md`](guidance-programs/usage.md): `usage.md` and its two parts
- [`guidance-programs/migration-plan.md`](guidance-programs/migration-plan.md): `migration-plan.md` and its two parts

They hold 232 lines: 134 reference, 57 decision, 41 dead. The ranges were set against each source file by a script, and every one of the
fifteen files is covered with no gap.

## How to read a line

- **Lines**: the range in the source file its section names. A range takes in the blank lines around its passage.
- **Kind**: `decision`, `reference` or `dead` (FR-020). A decision's line names its letter in the table below, where the three
  questions are answered once for all the lines that share it.
- **Marks**: `RULING` - at odds with a ruling of the GM's; `MODE` - worded by a mode; `WAITS` - joins a decision still to be
  converted; `STALE` - says something the tree does not bear out, corrected as it moves.
- A header line a split wrote ("Part 3 of ...") is dead: the new file has its own.

## The decisions

Every name but T28's is proposed. "Maps" is the mark T28 defines; without it a decision is about the tooling.

| | decision | could it have gone otherwise? | what is wrong when it is broken | what holds it |
|---|---|---|---|---|
| A | `MAPS_DRAWN_TRUE_SIZE` (T28 writes it), maps. One round scale for each kind of map; every footprint at its true size; two exceptions, the line floor and the location marker | yes: glyphs were once drawn at about twice their size | a reader measures a false distance, and one thing looks bigger than another that it is not | checks `scale_bar_present` and `size_bands` on a building sheet; for the rest the reviewers' question T28 adds, and its citations in code |
| B | `MAP_LABEL_WORDS`, maps. Which words a map carries: English for common nouns and Japanese for names, kanji that pass the triangle, only Imperial roads named, notes for the unusual alone, terms that mean what they say | yes: Japanese nouns throughout, every road named | a label tells the reader something false ("tithe" for a third) or nothing | checklist questions; three stand already in `buildings/part-9.md`, lines 27, 28 and 29, which T30 sorts |
| C | `WATER_FLOW_SETTLED_FIRST`, maps. The bearing of the water and the fall of the land are settled before anything is placed, each declared for itself; water never climbs | yes: take one from the other, or draw the water last | tanneries, drains and moats stand on the wrong side of the settlement, or water runs uphill | code: `rust/phases/src/driver/spec.rs` refuses a flow not within 90 degrees of the fall. A tier with no generator: a checklist question |
| D | `LEGACY_MAPS_FROZEN`, maps. A hand-drawn settlement map is never redrawn, rechecked or repaired; a new rule goes into the generator; a converted map's folder moves to the live tree | yes: fix each old map by hand, as was done until 2026-08-13 | hours go to maps being replaced, or the only copy of an exhibit is overwritten | code: `rust/gate/crates/pool/src/walk.rs` classes it frozen and `make map` answers `FROZEN` |
| E | `GENERATOR_PROVEN_ON_UNSEEN_SEEDS`, maps. A kind of map is converted when a run of seeds passes, and a second run nobody tuned on passes too; its spec asks only what a person knows | yes: accept hand-picked cases, as once happened | the generator fits the seeds it was tuned on and fails on the next map (24 of 24 fell to 19) | a checklist question at a conversion's close, answered by two `make cohort` runs; no check asks it today |
| F | `TIERS_SHARE_ONE_STAGE`, maps. A stage two tiers need is moved to a shared crate, never copied; the shared crate assumes no tier and calls none | yes: copy it, or grow the hamlet generator into a village one | two tiers drift apart unseen until their maps disagree | a checklist question on a new tier's plan, and a citation in `rust/phases/src/lib.rs`. The import test that held it went with the Python |
| G | `TIER_OWES_PLACEMENT_RULES`, maps. What no review judges any more, the generator of towns and cities guarantees: outcast quarters, status zoning, the border rule, the Imperial road's caption | yes: a reviewer judged them until 2026-10-01 | a town is drawn with its outcast quarter or its rank order wrong, and nobody looks | the `settlement-review` agent's item 4, on a new tier, lists the four and calls a missing one an error |
| H | `DRAWN_AS_THE_RECORD_SUPPORTS`, maps. A drawing follows the narrowest reading the sources support unless the GM says otherwise; a form attested only in modern times is not drawn | yes: draw what looks fuller, or copy the old exhibits | the map claims a past the sources do not give | `building-review`'s question "Realistic unless the GM says otherwise", and the claims check on the code |
| I | `BUILDING_TYPE_DECLARED_ONCE`, maps. What a type of building requires is stated in `types.json` alone; the tables are written from it | yes: a table by hand beside the check's own list | the page and the check require different things | `make building-programs CHECK=1`, in `make quick`; `program_complete` reads the same file |
| J | `NEW_MAP_AGREED_THEN_SHOWN`, maps. A new map is talked through and its idea chosen by the GM before it is drawn, and its picture is looked at by its author before he is told it is ready | yes: draw first and ask after | hours go into a layout he did not want, or he is the first to see a missing label | checklist questions; `buildings/part-9.md`, lines 25 and 48, ask both of a building sheet |
| K | `DEFECT_GETS_A_TEST`, tooling. A defect found on a map gets a test, of the placer that made it where one did; only what needs judgment goes to a reviewer | yes: fix the map and go on | the same defect comes back on the next map | a checklist question at a fix's hand-in; the builder rules ask it of a bug's fix |
| L | `PLACEMENT_HAS_ONE_GEOMETRY`, maps. The placer and its check read the same shapes, a place that follows from another thing is computed from it, and code never copies a check to guess its answer | yes: pin the coordinate, or test a center against a footprint | the placer passes what the check fails, or a place goes false when its neighbor moves | a citation in the placers and a checklist question on a new placement rule |

- **Shared with the other sortings.** D with `docs/guidance/engine/pool.md`, L with `docs/guidance/engine/placement/` (both T29's);
  B, H, I and J with `docs/guidance/maps/buildings/` (T30's); H with the research guidance (T32's); K with the ruling "FIX DEFECTS
  WHERE YOU FIND THEM" (T27's). Those lists were not written when this one was.
  The readers look for two decisions that are one (T34), and T35 gives each pair one name.
- **Decisions that stand already** and take a line here: `REVIEW_OWED_ON_OCCASION` and `COVERAGE_FLOOR_FULL`, both converted.
- **Still to be converted, so their lines wait**: `GATE_TIME_ATTRIBUTED`, `TARGET_TIME_RATCHETED`, `TOOL_CALLS_BATCHED` and
  `RESEARCH_CLAIMS_CHECKED`.

## Why a building program is reference

FR-020 names building programs as reference, and the reading bears it out. A composition rule or a knob of a program says what one kind
of building was, on the evidence of the research page its claim names. What was chosen is recorded there with its label: accurate,
deviation, convention or guess. `RESEARCH_CLAIMS_CHECKED` holds the claim, and a check in `rust/mode_a/src/audit/registry.rs` holds many
of the drawings. Two passages reach past one building and are decisions: the declaration (I) and realism (H).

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
`migration-plan/part-2.md` 7 (undated), 15 (2026-08-15) and 66 (2026-08-17). The trade of 2026-08-13 does have its record:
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
