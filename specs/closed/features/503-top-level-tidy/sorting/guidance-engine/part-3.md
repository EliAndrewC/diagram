# The engine guidance, sorted: part 3 of 6

Part of [guidance-engine.md](../guidance-engine.md), which says how a row is read. Here: `interactive-page.md`, `pool.md`, `test-cost.md`.

## `docs/guidance/engine/interactive-page.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-8 | Title and when to load | dead | - |  |
| 9-20 | A changed page is looked at in the GM's window, at 200% and at 100%; nothing cut short or clipped; the guide to sizes | decision, new | `PAGE_SEEN_AS_GM_READS_IT` |  |
| 22-29 | `merge.rs`: which marks may join into one path | reference | `l7r/diagram/interactive/CLAUDE.md` |  |
| 31-36 | A merged scatter is written as a path a 400 px cell, and why | decision, new | `PAGE_PICTURE_AT_LOW_ZOOM` | the same end, a page that answers at once; claimed at `TILE`, `rust/mode_a/src/page/merge.rs` |
| 38-44 | Below a screen scale the page is one picture, above it vector | decision, new | `PAGE_PICTURE_AT_LOW_ZOOM` |  |
| 46-49 | The pointer over the picture is answered from a map of kinds | reference | `l7r/diagram/interactive/CLAUDE.md` |  |
| 50-52 | Ink outside the map is dropped first | reference | `l7r/diagram/interactive/CLAUDE.md` |  |
| 53-56 | The picture carries no text; a lit kind is a wash over it | decision, new | `PAGE_PICTURE_AT_LOW_ZOOM` |  |
| 57-59 | Lit beads take no wash | decision, new | `PAGE_PICTURE_AT_LOW_ZOOM` |  |
| 60-62 | The placard is never hidden behind the picture | decision, new | `PAGE_PICTURE_AT_LOW_ZOOM` |  |
| 63-66 | The picture is made on the render's condition alone, so a test roll makes none | decision, new | `PAGE_PICTURE_AT_LOW_ZOOM` | `rust/mode_a/src/raster.rs` refuses a test's wide render |
| 67-69 | The picture is a JPEG, and how it is encoded | reference | `l7r/diagram/interactive/CLAUDE.md` |  |
| 71-72 | Where the figures and the priced alternatives are | reference | `l7r/diagram/interactive/CLAUDE.md` |  |
| 74-88 | The blue plot: engines tint by two rules, and what each map then shows | reference | `l7r/diagram/interactive/CLAUDE.md`, "The blue plot" | the files it names are gone; `rust/phases/src/field/states.rs` tints 45% of the lowest row, `rust/phases/src/field/polder.rs` every low plot |
| 89-93 | The pop-up must be true under both rules: never flatly "only a sample", nor "the wet ground" | decision, new | `MODAL_ONE_FOR_EVERY_MAP` (T30's) | `modal-depiction` judges it |

## `docs/guidance/engine/pool.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-6 | Title and when to load | dead | - |  |
| 7-22 | Two trees: live maps, and frozen hand-drawn ones; the tree decides, not the tier | decision, new | `LEGACY_MAPS_FROZEN` | **mode**: lines 14 and 16; 19 are frozen, not 18 |
| 24 | Which maps the pool holds is the GM's decision | decision, new | `POOL_MAPS_CHOSEN_BY_GM` |  |
| 26-28 | A converted map moves its folder | decision, new | `LEGACY_MAPS_FROZEN` |  |
| 30-34 | No generated render is tracked | decision, new | `RENDERS_DERIVED_NOT_TRACKED` |  |
| 36-40 | Everything that walks the pool asks the one walk | decision, new | `POOL_SHAPE_ASKED_OF_WALK` |  |
| 42-54 | A frozen map is never drawn again; one that breaks a later rule is converted, not mended | decision, new | `LEGACY_MAPS_FROZEN` | **mode**: line 44 |
| 56-59 | An engine change needs no flag to keep output identical | decision, joins | `DEFECT_IS_WRONG_OUTCOME.difference_stands` |  |
| 60-61 | 100% coverage of the Python wings above the hamlet | dead | - | the package is gone |
| 62-64 | A frozen map's file may be read by a test, never run or judged | decision, new | `LEGACY_MAPS_FROZEN` |  |
| 65-68 | A test that runs a live map leaves the committed files as it found them | decision, new | `COMMITTED_MAP_FILES_STEADY` |  |
| 70-79 | New rules land on the scripted path first; the pool stays uneven until converted, and the size of that is recorded | decision, new | `LEGACY_MAPS_FROZEN` |  |
| 81-93 | Scripted generation, and the Python package `hamletgen/` | dead | - | `docs/guidance/maps/migration-plan.md` holds the plan; the package is gone |
| 95-98 | A registry the placer reads is written by every builder of the thing | decision, new | `KIND_DECLARES_ITS_OVERLAPS` |  |
| 100-105 | A cohort is a stronger test than one map | decision, new | `ONE_MAP_PROVEN_BEFORE_MANY` |  |
| 107-112 | Measure the cohort's baseline first; a change of draws moves which seeds fail | decision, new | `ONE_MAP_PROVEN_BEFORE_MANY` |  |
| 114-119 | A seed that passed and now fails is a regression | dead | - | `docs/process/feature-work/part-2.md` holds it |

## `docs/guidance/engine/test-cost.md`

| lines | passage | kind | goes to | notes |
|---|---|---|---|---|
| 1-8 | Title, when to load, where costs are read | dead | - | `scripts/measure/gatecost.py` is gone |
| 9-19 | A test earns its time; ask for the cheaper form that still proves the property | decision, new | `TEST_COST_EARNED` |  |
| 20-23 | A test of the tooling runs the real thing, only when that tooling changed | decision, new | `TOOLING_TESTED_ON_REAL_THING` | "only when it changed" is `HOOK_SUITES_RUN_BY_CHANGE`'s already |
| 24-26 | The balance may swing back on evidence | decision, new | `TEST_COST_EARNED` |  |
| 28-37 | This machine's cores differ in speed: a slower reading may be a slower core | reference | `docs/process/measurement/part-3.md` |  |
| 38-40 | What it does not say of CodeBuild | dead | - | the remote runs were deleted |
| 42-43 | Timing that matters: idle machine, pinned, the core class named | reference | `docs/process/measurement/part-3.md` |  |
| 45-48 | A suite's time is not read from one run; take the file's, a median of three | reference | `docs/process/measurement/part-3.md` | `make test-file` and `make durations` are gone |
| 50-53 | Less work moves the wait only where it shortens the longest item | reference | `docs/process/measurement/part-3.md` |  |
| 54-73 | Test workers, rolls side by side, the roll cache | dead | - | pytest, xdist and the Python roll cache |
| 75-87 | The gate rolls only the maps that full coverage strictly needs; more rolls belong in a tier above | decision, new | `TEST_COST_EARNED` |  |
| 89-91 | The census that held it is gone | dead | - |  |
| 93-99 | A roll made for what a test does is a roll to question; ask whether two can be one | decision, new | `TEST_COST_EARNED` |  |
| 101-116 | How to ask whether two rolls can be one | reference | `TEST_COST_EARNED`, its reasons |  |
| 118-124 | Levers withdrawn for the Python suite | dead | - |  |
