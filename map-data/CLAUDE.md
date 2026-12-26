# The diagram engine - dev loop

Building maps and settlement maps are one project in one repository.
<!-- PROCESS: MAP_KINDS_NAMED_IN_WORDS.no_mode_letters, MAP_KINDS_NAMED_IN_WORDS.quotation_keeps_letters -->

Working on the engine (`rust/building_maps/`, `rust/phases/`, and the data and words here in `map-data/`), as opposed to drawing a map with it
(that is "Drawing a map" below). This file auto-loads under `map-data/`, and `pool/CLAUDE.md`
imports it. The project-wide doctrine - iterate once and gate once, the regression baseline in a
detached worktree, fix what you find, build what was asked, reviews on their occasion, the research ladder
and knobs, the `Research:` claims gate - is the root [`CLAUDE.md`](../CLAUDE.md); this file holds only what is
specific to the engine. Every command is a `make` target at the repository root, described in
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

`pool/` holds the live maps (its `CLAUDE.md` says what each folder has); `pool/legacy/` the frozen hand-drawn exhibits.

## The dev docs (load the one your task is in)

| doc | load it when |
|---|---|
| [`docs/process/map-work-checklist.md`](../docs/process/map-work-checklist.md) | you add a kind of thing, a rule of placement, a check, a probe or a file the engine reads, change a page or the pool, or leave a decision open: the questions, each with the decision it holds |
| [`docs/process/performance-checklist.md`](../docs/process/performance-checklist.md) | a gen or a check got slow (or "hangs"), or you are about to undo a time-for-memory trade |
| [`rust/gate/crates/pool/cache.md`](../rust/gate/crates/pool/cache.md) | a map is drawn again, or not, and you do not see why, or you change how maps are drawn |
| [`docs/process/LEGACY_MAPS_FROZEN/`](../docs/process/LEGACY_MAPS_FROZEN/CLAUDE.md) | you are about to touch a hand-drawn settlement map or convert one |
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
  `.compound.json`. A settlement map from its spec, for a hamlet alone. Read `pool/hamlets/inashiro/` for a scripted map and
  `pool/legacy/villages/kikuta/` for one drawn by hand. The finished map's checks are in `rust/phases/src/driver/check.rs`.
- **Sizes**: each kind of map's scale is on research question 0001's drawing page. How large one thing is beside another is on the page
  that carries its rule. The order of sources, China and then Japan, is in `docs/guidance/research/research-doctrine.md`.
- **The renderer** is `resvg` (`docs/process/container.md`).
- **The GM's setting notes**, read-only under `/host-l7r-repo/gm-assistant/setting/`: `village-headsmen.md` (a village, its strips and its
  headman), `median-domain.md` (samurai a town, and other sizes), `government.md` (who holds which office), `hierarchies.md` (province,
  county, village), `demographics.md` (populations), `castes.md`. Beside them, gm-assistant's temple skill says how a religious site is
  organized, and its relic skill has the worksheet for kanji.

## The always-on rules

**The goal they serve** (GM 2026-08-25, feature 133): *"iterations are expensive in terms of wall clock time. And if me asking for a
simple change results in half an hour of work being done when it should have only taken five minutes, then that limits the number of
changes that I can make in a single day."* And: *"This is a core motivation behind everything that we have done in the tooling, and
gating that exists for this repository. Every future session should keep this in mind as a project goal. both for the commands that
we choose to run and for the way in which we look for opportunities to improve our tooling and for how we interact with that
tooling."* The cheaper command that answers the question wins, and changes are batched so that one verification covers many. A
simple task that ran long is put to one of three causes - harder than expected, longer tests than needed, or more cycles than
needed (a small change, a long test, again) - and, where the cause is the tooling, the change to it is proposed.

**The loop** ([`docs/process/ONE_MAP_PROVEN_BEFORE_MANY/`](../docs/process/ONE_MAP_PROVEN_BEFORE_MANY/CLAUDE.md))

<!-- PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_by_target -->
- **Nothing runs outside make**: an engine entry point a target wraps is rewritten to that target; any other, a bare cargo or a
  foreign makefile is refused
  (`rust/guard/command_rules/src/guards/make_only_hooks.rs`; the gate's own binaries refuse a run outside make too, `rust/gate/crates/ci/src/ci/via_make.rs`). A refusal on correct
  work is a BUG in the guard to fix (it was always a MENTION mistaken for an INVOCATION).
- `make map MAP=pool/<tier>/<map>` draws one map - a hamlet, a generated compound or a hand sheet - through the generation cache
  (`rust/gate/crates/pool/src/cache.rs`) and prints `CACHED` / `REGENERATED` (with why) / `FROZEN`
  ([`rust/gate/crates/pool/cache.md`](../rust/gate/crates/pool/cache.md)). Iterate on that ONE map, `make quick` while iterating, `make rust-test CRATE=<dir>`
  for one crate's tests; `make done` runs once, backgrounded, never polled.
- **The cohort, by stage** (feature 386, the GM 2026-10-17): `make cohort` (N seeds from SEED, each refusal or broken rule named) after
  each fix. No landing owes a cohort while the port switch stands at `rust-only`, as it does (`make switches`), and `make cohort-landing`
  refuses.
- Never run a test BESIDE a running gate - two writers on the same pool maps is a source of false RED.
- Update the predictably-affected unit tests in the SAME edit as the engine change. **Cycle discipline**
  (GM 2026-08-26, feature 133 T10): re-read the WHOLE diff for convention misses before the first test run, fix everything a
  failing run lists before re-running, use the scaffold where one exists (`make task-add`, `make builder-brief`) and not a convention
  written by hand, and never write a number into a record that was not measured on the artifact, with the measuring tool where one exists.
<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.run_with_the_code -->
- **A check before the fix** (GM 2026-08-10, opening eleven defects on the Shiro Daika capital: *"which all need to be
  fixed after we add new automated checks to catch these issues in the future"*): for each defect the GM names, write
  the check and the fix and run both together (494 T94), keeping the diagnosis in the failure message. Prove
  the check RUNS at every tier it should: an exact `scale == "city"` test once skipped 74 rules at the capital tier.
<!-- PROCESS: PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS.computed_not_pinned -->
- **Derive, don't pin** (`PLACE_COMPUTED_FROM_WHAT_IT_FOLLOWS`): a feature defined by other geometry is computed from that geometry at draw time (a bank's
  bearing from the river at the wharf, a well grid from the streets that cross the quarter), and its check measures the
  CURRENT geometry, both bounds. A pinned coordinate fails silently once the river moves (GM 2026-08-10: *"the angle of
  the river changed slightly, but the angle of the granaries did not"*).
- **Did the wave move a map?** `make map` ends by saying whether the map's drawing (the generation cache's artifacts) differs
  from HEAD's, and `make maps-moved` says it of every live map (feature 429; 449 T230): HEAD's drawing is the mirror's
  render-sync one, so a map whose HEAD inputs are not the mirror's (a local commit of `rust/` or of its spec) is NOT COMPARED,
  never unchanged. Record that, never a scratch copy, which a test or `make map` may already have regenerated (feature 328
  wave 68 recorded Sawada unchanged after its board moved 76 degrees).
<!-- PROCESS: REVIEWED_TREE_FROZEN.engine_edit_waits -->
<!-- PROCESS: REVIEWED_TREE_FROZEN.own_tree_alone -->
<!-- PROCESS: REVIEWED_TREE_FROZEN.roll_freezes_tree -->
- **No engine edit in the tree a running map review reads** (the `engine_freeze_hooks` guard, feature 429): a review's verdict is
  keyed to the engine it read. One reading its own review tree (`/diagram/.worktrees/review`, 451 T164) leaves every other tree
  free (451 T175); one naming no tree freezes every tree the session owns, and a roll freezes the tree it runs in, so draft a fix
  outside it until they have returned.
- **Deleting a repair step** is measured on a fresh block rolled BEFORE the change, seed by seed
  (`make cohort N=48 SEED=<that block's first seed>`), bisecting any new failure: a fixed set of seeds once passed a deletion that a
  fresh seed showed to be a regression.
- **A CPU-time bound in a test** inflates 2-4x under load on this hybrid CPU: scale it by a calibration loop, never a hard-coded figure.
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.time_is_the_goal -->
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered -->
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.timing_two_sided -->
- **Time is the goal of performance work, calls the measure** (feature 435, the GM 2026-10-27: "timings are not a gate, but improving timings is the goal of any performance improvement ticket"): plan a speed change
  with `docs/process/question-lists/speed-ups.md` (`make task-add ... PERF=1`) - where the time goes, whether it removes work or only
  moves it (inlining, merging, writing a builtin out lowers the count, not the time), its growth with size - and read
  a before-and-after timing as evidence, never as a gate.
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.count_refuses -->
- **Counted work is the measure, timings only recorded** (feature 427 T03, the GM 2026-10-26: "keep recording the timings, but
  completely stop using timings as a gate on anything ... the call counts themselves are the thing that we are gating on"): the
  stages' counted operations, `make work-budget` (a hamlet stage) and `make budget-sheets` (a stage of a building or compound sheet),
  against their budgets (feature 443).

**Placement** ([`docs/process/map-work-checklist.md`](../docs/process/map-work-checklist.md) asks these in the plan)

- `MAP_RULE_KEPT_BY_ITS_PLACER`: the placer asks each rule's one test of a candidate before placing it; nothing is repaired after.
- `ROOM_GIVEN_BEFORE_PACKING`: no candidate passes, so give more room; never a relaxed rule or a refused map.
- `PLACEMENT_STAGE_ORDER`, `HOMESTEADS_PLACED_BEFORE_LANES`: water and fields, houses, then lanes. Most "wrong geometry" is wrong order.
- `NEW_KIND_NAMES_ITS_KEEPOUTS`: a new kind of thing says in one place what it may lie over.
- `CLEARANCE_JUDGED_BY_FOOTPRINT`: a gap is measured between recorded outlines, never centers, and no average stands in for the nearest thing.
- A roll is seeded by the map's seed and the knob's name (`rust/phases/src/pyrand.rs`). That is practice and not a rule: the GM,
  2026-09-08: *"I am actually okay with an upstream change in the number of random draws moving a map"*.

**The gate** ([`docs/process/MAP_RULE_KEPT_BY_ITS_PLACER/`](../docs/process/MAP_RULE_KEPT_BY_ITS_PLACER/CLAUDE.md)) - **a rule about a map is a test of the placer that makes it**
(feature 166): a seat a placer decides is its unit test; a property of a FINISHED map is a check in
`rust/phases/src/driver/check.rs`, which `make cohort` runs on every seed; placement and its test import the same predicate.

**Diagnostics** - `DIAGNOSTIC_OBSERVES_NEVER_RESTATES`: a probe prints the engine's own answer. Read geometry from the map's
record, not by running a generator again.

**Performance** ([`docs/process/performance-checklist.md`](../docs/process/performance-checklist.md))

- Every slow map drawing profiled here was *a per-candidate scan of geometry that does not change during the scan*: build the
  blocked ground ONCE and ask it per candidate (`OVERLAP_SCAN_INDEXED_ONCE`; the shapes: `docs/process/performance-checklist.md`).
<!-- PROCESS: OVERLAP_SCAN_INDEXED_ONCE.check_not_coarsened -->
- **Maps may ALWAYS change for speed** (GM 2026-09-30: *"They do NOT need to remain identical in output"*; 2026-10-18:
  *"anytime we are trying to make things faster, it's always okay for maps to change, so long as the changes don't violate
  our research findings"*), held to the rules and the research claims, rather than to byte-identity. A slow CHECK is INDEXED, never coarsened. Trust the A/B against HEAD.
- **So may any port or change** (GM 2026-11-18, `docs/process/feature-work/part-2.md`: *"remove any references to things needing to be bitwise
  identical or anything like that as an exactness standard"*): an output may differ so long as everything works - tests pass,
  callers get their job done, research claims hold - a drawn output must pass its checks, a ported check must still do its job (red fixtures fail, good sheets pass). The same code and
  seed still give the same map (reproducibility is not this standard).
- **Some slowness is bought memory** (GM 2026-10-05): read `docs/process/MEMORY_BOUGHT_WITH_TIME/` before
  undoing one; the RAM each undo costs goes to the GM.

**The pool** - `LEGACY_MAPS_FROZEN`: its 19 hand-drawn settlement maps are exhibits, never drawn again; the fix for one is
conversion. `ONE_MAP_PROVEN_BEFORE_MANY`: a cohort of seeds is a stronger test than one map, and a seed that passed before your
change and fails after it is a REGRESSION.

**A fix that FAILED is recorded at the point of change** (a comment beside the code it concerns), so
a later session does not re-try it. **Before you build on a property of the engine, check whether anyone DECIDED it**
(`TASK_APPROACH_ANSWERED.property_traced`); a decision left open
carries its sketch (`PLAN_LINTED_BEFORE_REVIEW.open_decision_sketched`).
