# The factory's other gate and guard crates read for map modules (F532 T11, 2026-12-28)

**Answer.** 35 more modules are the map project's by main use, with 16 suites and scripts that serve them: 90 files. On its side in `.settings/split/`, they take the ties of the
first three kinds from 13,334 to 11,819, and the files with ties in tests and comments alone from 842 to 809. No crate is the maps' whole, as `review_owed` was.

Method: `make split-count` and its `TIES=` lists on base 91cc167f03, before and after; `marks.pl` for the ties of each module beside the decisions it cites; `files.pl` of
`f532-one-crate-trial` for the files with ties in tests and comments alone. Every module with 3 ties or more outside its tests was read by its opening lines, every one that
cites a decision marked as the maps' too, and in doubt by its callers. The marks alone settle few: a map module may cite none, or a general decision.

| | before | after |
|---|---|---|
| code built on the maps' code | 220 | 364 |
| folders and files named | 3,668 | 3,461 |
| words | 9,446 | 7,994 |
| the three together | 13,334 | 11,819 |
| ... of them working | 2,158 | 2,000 |
| files with working ties by name or word | 365 | 316, 8 of them written by a program |
| files with ties in tests and comments alone | 842 | 809 |
| unplaced files | 0 | 0 |

T09's note says 843 files and 13,335 ties, one more of each; why was not looked for.

**The 90 files held 1,734 ties**, 1,249 in Rust and 485 in suites and scripts. The total fell by 1,515: the factory's own code calls these modules and names their files, which is a tie now
and was none before. Those 219 ties more, 144 of them in code built on the maps' code, are no loss: they show where a list of the project's own commands and guards has to be read.

## What moved

- Guards: `phase_source_hooks` (205 ties), `engine_freeze_hooks` (120), `pair_hooks` (95), `check_bundle_hooks` (95), `claims_file_hooks` (37) and `new_file_hooks` (32), with their suites.
- Shared by the guards: `fixloop`, `budget` and `pages` of the check rounds, `parked`, `switches` and `research_boxes`, `map_work`, `attempts`, `consulted`, `blocked`, and `backfill_parts`, which is the money tooltips'.
- In the gate: the research, claims and port `switches`; `research_boxes`, `citation_inventory` and `item_labels` of the checks; `depiction_replay`, `popup_rounds`, `inventory` and `fresh_tally` of the measurements;
  `page_queue` and the pages tree's filing; `phase_sources`, `engine_edit`, `agent_sync`, `insert`, `work_budget_view`, `rustc`'s `map_work`, and the two `research` modules of the filing and the brief.
- Scripts: `entry-gate.sh` and `review-tree.sh`, which start only map or record checks.

Three of them hold a part of the factory's, and are marked `held`: `pair_hooks.rs` (the hourly step-back), `check_bundle_hooks.rs` (every dispatch put to the check state) and `ci`'s `switches.rs` (the knobs shown).

## What stays the factory's, though it names the maps much

- `core/src/build.rs` cites one marked decision alone, yet the build's id it reads serves the lane too; its lists of the record's crates are what a setting would hold.
- The check state (`rounds`, `handle`, `store`), the arbiter, the review ledger, `push.rs`, `cheap.rs` and `long_runs.rs`: general, with the maps' checks named in lists.
- What waits on a claims check (`claims_wait`, two `claims_owed`) and what starts research sessions (`lane_dispatch`'s `research`): the decisions they cite are the factory's.
- `map_data.rs`, the one place that holds the name of the maps' folder: a setting takes its place.
- Five files of recorded commands in `tests/hooks/fixtures/` hold 3,419 of the 11,819 ties. They are what sessions once typed, and stage 3 can leave them or draw them anew in one task.

**What it does not show.** Modules with fewer than 3 ties and no marked decision were gone through by name alone. Whether each placed module can be taken out of its crate is not tried; none was moved.
