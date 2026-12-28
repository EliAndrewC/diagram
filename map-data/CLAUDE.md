# The diagram engine - dev loop

Building maps and settlement maps are one project in one repository.
<!-- PROCESS: FOLDER_GUIDE_IS_AN_INDEX.kept_where_needed -->
<!-- PROCESS: MAP_KINDS_NAMED_IN_WORDS.no_mode_letters, MAP_KINDS_NAMED_IN_WORDS.quotation_keeps_letters -->

Working on the engine (`rust/building_maps/`, `rust/phases/`, and the data and words here in `map-data/`), as opposed to drawing a map with it
(that is "Drawing a map" below). This file auto-loads under `map-data/`, and `pool/CLAUDE.md`
imports it. The project-wide doctrine - iterate once and gate once, the regression baseline in a
detached worktree, fix what you find, build what was asked, reviews on their occasion, the research ladder
and knobs - is the root [`CLAUDE.md`](../CLAUDE.md), and the `Research:` claims the code carries are
[`docs/process/RESEARCH_CLAIMS_CHECKED/`](../docs/process/RESEARCH_CLAIMS_CHECKED/CLAUDE.md); this file holds only what is specific to the engine.
Every command is a `make` target at the repository root, described in
[`docs/generated/make-targets.html`](../docs/generated/make-targets.html) (generated from the Makefile's `##` lines).

## Where things live

The engine is Rust, and each crate has its own `CLAUDE.md` index: open the one your task is in. The Python engine is deleted; it is in git
history, and nothing here is Python.

| path | what is in it | open it when |
|---|---|---|
| `rust/phases/` ([its index](../rust/phases/CLAUDE.md)) | the hamlet generator, stage by stage. The stages set aside are in `rust/parked/` | you change how a hamlet is placed, drawn or checked |
| `rust/building_maps/` ([its index](../rust/building_maps/CLAUDE.md)) | building and compound maps: a hand sheet's captions and page, a compound drawn whole from its `<map>.compound.json`, the audit | you change a building map's drawing, its checks or its page |
| `rust/building_maps/src/caption_place.rs`, `caption_place/` | the one caption placer | you add a captioned feature (name its subject and declare its caption, never pick a seat), or a caption sits wrong |
| `rust/gate/crates/pool/` ([`cache.md`](../rust/gate/crates/pool/cache.md)) | how a map is drawn again, cached and indexed: the pool walk, the generation cache, `make map`, `make render-sync` | the cache behaves oddly, or you change how drawing is driven |
| [`interactive/`](interactive/CLAUDE.md) | the clickable page's words, style and script, and how a kind of feature is tagged | you add a kind, change what a pop-up says, or a sheet is refused for ink with no kind |
| [`buildings/types.json`](buildings/types.json) | the building types, each declared once with its program | you add or change a building type |
| [`tools/`](tools/CLAUDE.md) | which command answers which question about a map | a map came out wrong and you need to ask why, or a number needs measuring |
| [`tests/`](../tests/CLAUDE.md) | the guard suites, and the fixtures the Rust tests read | you need a fixture or a guard's suite |

`pool/` holds the maps (its `CLAUDE.md` says what each folder has).

## The dev docs (load the one your task is in)

| doc | load it when |
|---|---|
| [`docs/process/map-work-checklist.md`](../docs/process/map-work-checklist.md) | you add a kind of thing, a rule of placement, a check, a probe or a file the engine reads, change a page or the pool, or leave a decision open: the questions, each with the decision it holds |
| [`docs/process/performance-checklist.md`](../docs/process/performance-checklist.md) | a gen or a check got slow (or "hangs"), or you are about to undo a time-for-memory trade |
| [`rust/gate/crates/pool/cache.md`](../rust/gate/crates/pool/cache.md) | a map is drawn again, or not, and you do not see why, or you change how maps are drawn |
| [`docs/process/when-a-fix-fails.md`](../docs/process/when-a-fix-fails.md) | a fix is not working and you are about to try another |
| [`docs/process/reviews.md`](../docs/process/reviews.md) | you are about to launch a review check or write a feature's `## Occasions` |
| [`pool/CONVERSION.md`](../pool/CONVERSION.md) | you script a settlement map, or finish a conversion: which kinds have a generator, and what each next one must learn |
| [`interactive/modals.md`](interactive/modals.md), [`modals-particular.md`](interactive/modals-particular.md) | you write or check what a pop-up says |
| [`docs/process/TEST_COST_EARNED/`](../docs/process/TEST_COST_EARNED/CLAUDE.md) | you are adding a test that rolls a map, or asking why the suite costs what it does |
| [`docs/process/rust-code.md`](../docs/process/rust-code.md) | you write or review Rust: lint exceptions, function length, tests, constants, lists that repeat code |
| [`map-data/interactive/page-drawing.md`](interactive/page-drawing.md) | a page is slow, a merge or a hover is wrong, or you edit what the wet paddy's pop-up says |

Deferred engineering is filed as features; `make open-features` lists the open ones. The append-only run
records (run, perf, bypass and cohort logs) are the repository's store, `<git common dir>/l7r-records/`
(`/diagram/.git/l7r-records/`, which every tree shares), outside the tree (462 T595); what they are is in the header of `rust/guard/shared/records/src/records.rs`.

## Drawing a map

What a new map shows is settled with the GM first: `docs/process/map-work-checklist.md`, "A new map", puts the questions, of the talk, the water,
the labels and the first look. The vocabulary of a building map is `buildings/drawing.md`; a settlement map follows the research, whose index
by tier is `research/contents.json#tiers`. Both share the labels (`docs/process/MAP_LABEL_WORDS/`) and the author's own look.

- **How it is drawn**: a building or compound map by hand from the template that `buildings/drawing.md` names, or whole from a
  `.compound.json`. A settlement map from its spec, for a hamlet alone. Read `pool/hamlets/inashiro/` for a scripted map. The
  finished map's checks are in `rust/phases/src/driver/check.rs`.
- **Sizes**: each kind of map's scale is on research question 0001's drawing page. How large one thing is beside another is on the page
  that carries its rule. The order of sources, China and then Japan, is in `docs/process/CHINA_FIRST_THEN_JAPAN/`.
- **The renderer** is `resvg` (`docs/process/container.md`).
- **The GM's setting notes**, read-only under `/host-l7r-repo/gm-assistant/setting/`: `village-headsmen.md` (a village, its strips and its
  headman), `median-domain.md` (samurai a town, and other sizes), `government.md` (who holds which office), `hierarchies.md` (province,
  county, village), `demographics.md` (populations), `castes.md`. Beside them, gm-assistant's temple skill says how a religious site is
  organized, and its relic skill has the worksheet for kanji.

## The always-on rules

**The goal they serve**: a simple change should take minutes, so that the GM can make many in a day (`F133/gm-request.md`, 2026-08-25). The cheaper
command that answers the question wins, and changes are batched so that one verification covers many. A simple task that ran long is put to
one of three causes - harder than expected, longer tests than needed, or more cycles than needed - and, where the cause is the tooling, the
change to it is proposed.

**The loop** ([`docs/process/ONE_MAP_PROVEN_BEFORE_MANY/`](../docs/process/ONE_MAP_PROVEN_BEFORE_MANY/CLAUDE.md))

<!-- PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_by_target -->
- **A command outside make**: an engine entry point a target wraps is rewritten to that target; any other, a bare cargo or a foreign
  makefile is refused. A refusal of correct work is a bug in the guard, to be fixed
  (`rust/guard/command_rules/src/guards/make_only_hooks.rs`).
- `make map MAP=pool/<tier>/<map>` draws one map - a hamlet, a generated compound or a hand sheet - and prints `CACHED`, `REGENERATED` (with
  why) or `FROZEN`. Iterate on that ONE map, with `make quick`, and `make rust-test CRATE=<dir>` for one crate's tests; `make done` runs
  once, backgrounded, never polled.
- `make cohort` (N seeds from SEED, each refusal or broken rule named) after each fix. No landing owes a cohort while the port switch stands
  at `rust-only` (`make switches`), and `make cohort-landing` refuses.
- Never run a test beside a running gate: two writers on the same pool maps give a false red.
- Update the unit tests a change will break in the SAME edit. Re-read the whole diff before the first test run, and fix everything a
  failing run lists before running again. Write no number into a record that was not measured on the artifact.
<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.run_with_the_code -->
- **A check with the fix** (GM 2026-08-10, opening eleven defects on the Shiro Daika capital: *"which all need to be
  fixed after we add new automated checks to catch these issues in the future"*): for each defect the GM names, write
  the check and the fix and run both together, keeping the diagnosis in the failure message. Prove
  the check RUNS at every tier it should.
<!-- PROCESS: PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS.computed_not_pinned -->
- **Derive, don't pin** (`PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS`): a place that follows from other geometry is computed from it at draw time, and
  its check measures the CURRENT geometry, both bounds. A pinned coordinate fails silently once the river moves (GM 2026-08-10: *"the angle of
  the river changed slightly, but the angle of the granaries did not"*).
- **Did a change move a map?** `make map` ends by saying whether the drawing differs from HEAD's, and `make maps-moved` says it of every live
  map. `NOT COMPARED` is never "unchanged". Record that answer, never a comparison with a scratch copy, which a test may already have redrawn.
<!-- PROCESS: REVIEWED_TREE_FROZEN.engine_edit_waits -->
<!-- PROCESS: REVIEWED_TREE_FROZEN.own_tree_alone -->
<!-- PROCESS: REVIEWED_TREE_FROZEN.roll_freezes_tree -->
- **No engine edit in the tree that a running map review reads, or that a roll runs in** (`docs/process/REVIEWED_TREE_FROZEN/`): draft the fix
  outside it until they have returned.
- **Deleting a repair step** is measured on a fresh block rolled BEFORE the change, seed by seed
  (`make cohort N=48 SEED=<that block's first seed>`), bisecting any new failure: a fixed set of seeds once passed a deletion that a
  fresh seed showed to be a regression.
- **A CPU-time bound in a test** inflates 2-4x under load on this hybrid CPU: scale it by a calibration loop, never a hard-coded figure.

**Placement** ([`docs/process/map-work-checklist.md`](../docs/process/map-work-checklist.md) asks these in the plan)

- `MAP_RULE_KEPT_BY_ITS_PLACER`: the placer asks each rule's one test of a candidate before placing it; nothing is repaired after. So a seat
  a placer decides is its unit test, and a property of a FINISHED map is a check in `rust/phases/src/driver/check.rs`, which `make cohort`
  runs on every seed; placement and its test import the same predicate.
- `ROOM_GIVEN_BEFORE_PACKING`: no candidate passes, so give more room; never a relaxed rule or a refused map.
- `PLACEMENT_STAGE_ORDER`, `HOMESTEADS_PLACED_BEFORE_LANES`: water and fields, houses, then lanes. Most "wrong geometry" is wrong order.
- `NEW_KIND_NAMES_ITS_KEEPOUTS`: a new kind of thing says in one place what it may lie over.
- `CLEARANCE_JUDGED_BY_FOOTPRINT`: a gap is measured between recorded outlines, never centers, and no average stands in for the nearest thing.
- A roll is seeded by the map's seed and the knob's name (`rust/phases/src/pyrand.rs`). A map moved by a change in the number of draws
  upstream is no fault (the GM, 2026-09-08, `F219/request.md`).
- `DIAGNOSTIC_OBSERVES_NEVER_RESTATES`: a probe prints the engine's own answer. Read geometry from the map's record, not by running a
  generator again.

**Performance** ([`docs/process/performance-checklist.md`](../docs/process/performance-checklist.md))

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.time_is_the_goal -->
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered -->
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.timing_two_sided -->
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.count_refuses -->
- **Time is the goal, counted work the gate** (`docs/process/TIME_THE_GOAL_COUNT_THE_GATE/`): a speed change is planned with
  `docs/process/question-lists/speed-ups.md` (`make task-add ... PERF=1`) and judged by the time it saves, timed on both versions. What refuses is
  a stage's counted operations against its budget: `make work-budget` (a hamlet stage), `make budget-sheets` (a sheet's).
<!-- PROCESS: OVERLAP_SCAN_INDEXED_ONCE.check_not_coarsened -->
- Every slow drawing profiled here read unchanging geometry again for each candidate: build the blocked ground ONCE and ask it per candidate
  (`OVERLAP_SCAN_INDEXED_ONCE`). A slow CHECK is indexed, never coarsened.
- **The same code and seed give the same map**, after a speed change too. What else holds when a change moves the maps:
  `docs/process/feature-work/part-2.md`.
- **Some slowness is bought memory**: read `docs/process/MEMORY_BOUGHT_WITH_TIME/` before undoing one; the RAM each undo costs goes to the GM.

**The pool** - the 19 hand-drawn settlement maps of `pool/legacy/` are exhibits, never drawn again; the fix for one is conversion. Read
[`docs/process/LEGACY_MAPS_FROZEN/`](../docs/process/LEGACY_MAPS_FROZEN/CLAUDE.md) before you touch or convert one.
A cohort of seeds is a stronger test than one map, and a seed that passed before your change and fails after it is a REGRESSION.

**Every rendering decision is labeled at its point of change**: historically accurate, deliberate deviation, map drawing convention, guess
(searched, silent) or unresearched. An unlabeled guess is the one failure; a `GUESS` or `UNRESEARCHED` number is a knob, never a target to
defend.

**A fix that FAILED is recorded at the point of change** (a comment beside the code it concerns), so
a later session does not re-try it. **Before you build on a property of the engine, check whether anyone DECIDED it**
(`TASK_APPROACH_ANSWERED.property_traced`); a decision left open
carries its sketch (`PLAN_LINTED_BEFORE_REVIEW.open_decision_sketched`).
