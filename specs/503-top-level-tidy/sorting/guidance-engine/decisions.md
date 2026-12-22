# The engine guidance, sorted: the new decisions

Part of [guidance-engine.md](../guidance-engine.md). The 23 decisions the six parts name and no process decision holds yet, each with the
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
| `KIND_DECLARES_ITS_OVERLAPS` | each rule keeps its own list of kinds | a new thing lies on another unseen | the kind: `every_mark_drawn_is_a_registry_kind_in_the_census` (`rust/phases/src/driver/tests.rs`). The overlap: nothing in Rust today, so a question |
| `OVERLAP_SCAN_INDEXED_ONCE` | a plain scan, or a coarser check | minutes a map, or faults let by | a question, the GM having declined a check and an agent; `make work-budget-review` counts the work |
| `RENDER_TIME_TRADED_FOR_MEMORY` | draw more tiles at once | the containers run out of memory | a citation at `TILE_WORKERS` (3) and `RESVG_SLOTS` (4), `rust/mode_a/src/raster.rs` |
| `LEGACY_MAPS_FROZEN` | fit the old maps to each new rule | the exhibits change, and time goes to maps being replaced | the kind `Frozen` in `rust/gate/crates/pool/src/walk.rs`, which `make map` never draws |
| `POOL_MAPS_CHOSEN_BY_GM` | a session adds or removes one | a map he did not ask for | a question, asked where a new map owes its review |
| `RENDERS_DERIVED_NOT_TRACKED` | commit the pictures | stale pictures in git | `.gitignore`; the `render-sync` recipe |
| `POOL_SHAPE_ASKED_OF_WALK` | each reader globs for itself; ten had drifted | maps skipped in silence | a citation at `rust/gate/crates/pool/src/walk.rs`; a question |
| `MAP_CACHE_SERVES_NO_STALE_MAP` | key a map on hashes of the sources | an old map shown as the new one | `rust/gate/crates/pool/src/cache/tests.rs` |
| `ONE_MAP_PROVEN_BEFORE_MANY` | sweep every map first | a rule right on one map breaks its tier | `TIERS` in `rust/gate/crates/pool/src/maps.rs`, the scope `make maps` picks, `make cohort`; a question for the values of a knob |
| `PAGE_PICTURE_AT_LOW_ZOOM` | draw the page all in vector | a slow page, a hidden placard, beads that never look lit | the claims in `rust/mode_a/src/raster.rs` and the notes in `l7r/diagram/interactive/assets/page.css`. No test was found |
| `PAGE_SEEN_AS_GM_READS_IT` | look at 100% alone | text cut short at 200% | the plan template's question "A changed page is looked at as the GM sees it" |

## About the work

| decision | could have gone otherwise | broken, it gives | held by |
|---|---|---|---|
| `OUTPUT_JUDGED_BY_USE_NOT_BYTES` | hold a change to identical output | good work refused | question 6 of `docs/process/performance-checklist.md`. The rule stands today in `docs/process/feature-work/part-2.md` |
| `CHECK_PROVEN_TO_FIRE` | trust a green check | a check that judges nothing passes | `a_planted_break_is_named` (`rust/phases/src/driver/check/tests.rs`); the bad sheets named in `rust/mode_a/src/audit/registry.rs`; a question for a new check |
| `SPEED_JUDGED_BY_COUNTED_WORK` | refuse on the time taken | the machine's load decides | `make work-budget-review`; `docs/process/performance-checklist.md` |
| `TEST_COST_EARNED` | roll maps freely in tests, or mock the tooling | a slow gate, or a fault the mock hides | the notice in `rust/guard/command_rules/src/guards/guard_file_hooks.rs`, whose file `tests/rolls.py` is gone; so a question |
| `RUST_FUNCTION_LINE_CAP` | a cap of 50, or none; trimming to fit | functions nobody can follow | `clippy.toml`; `l7r-gate rust fn-length` |
| `RUST_LINTED_BY_ONE_TOOL` | several linters; `allow` | exceptions that outlive their need | the lints in `rust/Cargo.toml` ask the reason; nothing refuses an `allow` that gives one |
| `OUTSIDE_SERVICE_TESTED_ON_RESPONSES` | mock the transport | a real reply breaks what passed | a question |
| `NO_MACHINE_PATH_IN_CODE` | write the path out | code that fails in another tree | a question; a check could hold it |
| `DIAGNOSTIC_OBSERVES_NEVER_RESTATES` | work the rule out again beside it | a confident wrong answer | the shared rule in `l7r/diagram/tools/CLAUDE.md`; a question |
