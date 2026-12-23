# The engine guidance, sorted: the new decisions

Part of [guidance-engine.md](../guidance-engine.md). The 26 decisions the six parts name and no process decision holds yet, each with the
standard's three answers (FR-020). The names are proposals. **Maps**: whether it carries the mark of a decision about maps (T28). "A
question" is a checklist question still to be written, where nothing in the code can hold the rule.

A `PROCESS:` citation is read today under `rust/gate`, `rust/guard`, `scripts`, `Makefile`, `.claude/agents` and `docs`, and not under
`rust/phases` or `rust/mode_a`. A row that rests on a citation there needs that widened first (T28, T44).

## About maps

| decision | could have gone otherwise | broken, it gives | held by |
|---|---|---|---|
| `MAP_RULE_KEPT_BY_ITS_PLACER` | audit and repair the finished map, as the Python engine did | a fault that comes back on the next seed | the plan template's question "Placed right, never repaired"; the finished map's check, `rust/phases/src/driver/check.rs`, which `make cohort` runs. Nothing tells a repair from a placement |
| `PLACEMENT_STAGE_ORDER` | lanes first, which was tried | lanes and houses fight for ground, and nothing says so | the approach checklist's question on order; a citation at `rust/phases/src/driver.rs` |
| `GAPS_MEASURED_FROM_FOOTPRINTS` | measure from centers, or from circles round them | things that overlap pass | `lies_over` in `rust/phases/src/driver/check.rs`, which asks whole areas; a question for a new rule |
| `KIND_DECLARES_ITS_OVERLAPS` | each rule keeps its own list of kinds | a new thing lies on another unseen | nothing in Rust today, so a question |
| `DRAWN_INK_HAS_A_KIND` (one with T30's) | tag the main features alone | the page cannot say what was clicked | `every_mark_drawn_is_a_registry_kind_in_the_census` (`rust/phases/src/driver/tests.rs`): no mark is unnamed. It compares with 24 kinds typed into the test and does not read the registry. On a sheet, the census T30 names |
| `OVERLAP_SCAN_INDEXED_ONCE` | a plain scan, or a coarser check | minutes a map, or faults let by | a question, the GM having declined a check and an agent; `make work-budget-review` counts the work |
| `RENDER_TIME_TRADED_FOR_MEMORY` | draw more tiles at once | the containers run out of memory | a citation at `TILE_WORKERS` (3) and `RESVG_SLOTS` (4), `rust/mode_a/src/raster.rs` |
| `LEGACY_MAPS_FROZEN` | fit the old maps to each new rule | the exhibits change, and time goes to maps being replaced | the kind `Frozen` in `rust/gate/crates/pool/src/walk.rs`, which `make map` never draws |
| `POOL_MAPS_CHOSEN_BY_GM` | a session adds or removes one | a map he did not ask for | a question, asked where a new map owes its review |
| `RENDERS_DERIVED_NOT_TRACKED` | commit the pictures | stale pictures in git | `.gitignore`; the `render-sync` recipe |
| `FAILED_MAP_STOPS_NO_OTHER` | stop at the first map that fails | one bad map leaves the index and the site old | the `render-sync` recipe, which runs its three steps and exits 1 at the end |
| `COMMITTED_MAP_FILES_STEADY` | write the time taken in a map's record; let a test draw over the committed files | files change where no map did, and a real change is lost among them | a question |
| `POOL_SHAPE_ASKED_OF_WALK` | each reader globs for itself; ten had drifted | maps skipped in silence | a citation at `rust/gate/crates/pool/src/walk.rs`; a question |
| `MAP_CACHE_SERVES_NO_STALE_MAP` | key a map on hashes of the sources | an old map shown as the new one | `rust/gate/crates/pool/src/cache/tests.rs`, for the reads an engine reports. A read it does not report is invisible to the cache and to those tests, so a question for a new read, still to be written: is it reported through `reads::note` (`rust/mode_a/src/reads.rs`)? |
| `ONE_MAP_PROVEN_BEFORE_MANY` | sweep every map first | a rule right on one map breaks its tier | `TIERS` in `rust/gate/crates/pool/src/maps.rs`, the scope `make maps` picks, `make cohort`; a question for the values of a knob |
| `PAGE_PICTURE_AT_LOW_ZOOM` | draw the page all in vector, a scatter as one path (cells of 200 and 800 px were priced), a picture for a test too | a slow page, a hidden placard, beads that never look lit | the claims in `rust/mode_a/src/raster.rs` and at `TILE` in `rust/mode_a/src/page/merge.rs`; the refusal of a test's wide render in `raster.rs`; the notes in `l7r/diagram/interactive/assets/page.css` |
| `PAGE_SEEN_AS_GM_READS_IT` | look at 100% alone | text cut short at 200% | a question, still to be written: the plan template has none, and the source says no check holds it |

## About the work

| decision | could have gone otherwise | broken, it gives | held by |
|---|---|---|---|
| `CHECK_PROVEN_TO_FIRE` | trust a green check | a check that judges nothing passes | `a_planted_break_is_named` (`rust/phases/src/driver/check/tests.rs`); the bad sheets named in `rust/mode_a/src/audit/registry.rs`; a question for a new check |
| `TIME_THE_GOAL_COUNT_THE_GATE`: time is the goal, and the count of work is what refuses | refuse on the time taken, or serve the count for itself | the machine's load decides, or calls fall and nothing is faster | `make work-budget-review` refuses; `docs/process/performance-checklist.md` keeps a two-sided timing as evidence |
| `TEST_COST_EARNED` | roll maps freely in tests | a slow gate | the notice in `rust/guard/command_rules/src/guards/guard_file_hooks.rs`, whose file `tests/rolls.py` is gone; so a question |
| `TOOLING_TESTED_ON_REAL_THING` | mock `make`, git and the shell | a fault the mock hides | a question |
| `RUST_FUNCTION_LINE_CAP` | a cap of 50, or none; trimming to fit | functions nobody can follow | `clippy.toml`; `l7r-gate rust fn-length` |
| `RUST_LINTED_BY_ONE_TOOL` | several linters; `allow` | exceptions that outlive their need | the lints in `rust/Cargo.toml` ask the reason; nothing refuses an `allow` that gives one |
| `OUTSIDE_SERVICE_TESTED_ON_RESPONSES` | mock the transport | a real reply breaks what passed | a question |
| `NO_MACHINE_PATH_IN_CODE` | write the path out | code that fails in another tree | a question; a check could hold it |
| `DIAGNOSTIC_OBSERVES_NEVER_RESTATES` | work the rule out again beside it | a confident wrong answer | the shared rule in `l7r/diagram/tools/CLAUDE.md`; a question |

## Shared with the other lists

Two rows go to a decision another list answers: `ROOM_BEFORE_PACKING` (T32's, `guidance-research.md`), `MODAL_ONE_FOR_EVERY_MAP`
(T30's, `guidance-buildings.md`). And these borders hold between names that meet:

- `MAP_RULE_KEPT_BY_ITS_PLACER` says WHERE a rule lives: one predicate, asked by the placer and by the check. `DEFECT_GETS_A_TEST` (T31's K)
  says a defect found is owed a test at all. `CHECK_PROVEN_TO_FIRE` says a check is shown to catch its fault, and measures the drawing.
- `GAPS_MEASURED_FROM_FOOTPRINTS` says WHAT is measured. `PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS` (T31's L) is about a place that depends on another.
