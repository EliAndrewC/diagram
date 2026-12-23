# The diagram engine - dev loop

Building maps and settlement maps are one project in one repository.

Working on the engine (the `l7r/diagram/` packages and the pool generators), as opposed to drawing a map with it (that
is [`docs/guidance/maps/usage.md`](../../docs/guidance/maps/usage.md)). This file auto-loads under `l7r/diagram/`, and `pool/CLAUDE.md`
imports it. The project-wide doctrine - iterate once and gate once, the regression baseline in a
detached worktree, fix what you find, build what was asked, reviews on their occasion, the research ladder
and knobs, the `Research:` claims gate - is the root [`CLAUDE.md`](../../CLAUDE.md); this file holds only what is
specific to the engine. Every command is a `make` target at the repository root, described in
[`docs/generated/make-targets.html`](../../docs/generated/make-targets.html) (generated from the Makefile's `##` lines).

## Where things live

The engine is grouped by what a module is FOR, and each package carries its own `CLAUDE.md` index: open the one your
task is in.

**The hamlet engine is Rust** (feature 444 amendment 11): the Python hamlet engine - `hamletgen/`, `settlement/`, `waterfields/`,
`sitegen/`, `overlap/` - was deleted on 2026-11-07 and lives in git history; the stages are `rust/phases/` (the ones after the
last efficient stage parked in `rust/parked/`), and the stage-by-stage reference is `docs/generated/placement-stages-frozen/`.

| path | what is in it | load its index when |
|---|---|---|
| `rust/gate/crates/pool/` ([`rust/gate/crates/pool/cache.md`](../../rust/gate/crates/pool/cache.md)) | how a map is regenerated, cached, rendered and indexed: the pool walk, the generation cache, `make map`'s one driver, the pool index and main's `make render-sync` (feature 449 T220-T222; the Python `pipeline/` package deleted by T222) | the cache behaves oddly, or you change how generation is DRIVEN |
| [`interactive/`](interactive/CLAUDE.md) | the interactive HTML page: the feature-class vocabulary, the modals, the page writer, the record's build | you add a KIND of feature, change what a modal says, or the map-vocabulary gate test fired |
| `rust/mode_a/src/caption_place.rs`, `rust/mode_a/src/labels/` | THE ONE CAPTION PLACER (feature 266) and the hand sheet's reader, in Rust (rebuilt from its derivation by feature 449 T202; the Python `labels/` package deleted by T152) | you add a captioned feature (name its SUBJECT and declare its caption; never pick a seat), or a caption sits wrong |
| [`buildings/types.json`](buildings/types.json) | the Mode A building TYPES, declared once (feature 254; read by `rust/mode_a` and the pool walk, no Python left beside it since 449 T222) | you add or change a building type or its program |
| `rust/mode_a/src/compound/` and each generated sheet's `<map>.compound.json` | the Mode A compound generator (feature 449 T152: rebuilt in Rust from `specs/449-rust-codebase/derivations/T208-compound.md`; the Python `compound*.py` and `well_gear.py` deleted): the program read from its spec, the perimeter-first seating, the parts, the open ground, the sheet written; `l7r-mode-a compound <spec>` | you change a compound plan's draft or its program |
| `rust/mode_a/src/dwellings.rs` (the Python `dwellings.py` deleted with the page writer it served, feature 449 T150) | what counts as a DWELLING, in one leaf module with no imports of its own | a count of houses or households disagrees between two readers |
| [`tools/`](tools/CLAUDE.md) | read-only diagnostics and audits | a map came out wrong and you need to ask WHY, or a number needs measuring |
| [`tests/`](../../tests/CLAUDE.md) | the guard suites and the fixtures the Rust tests read; no Python test is left (feature 449 T211, T213) | you need to find a fixture or a guard's suite |

`pool/` holds the shipped maps (each folder its spec - a hamlet's `.spec.json`, a compound's `.compound.json`, a hand sheet's `.svg` - its renders and `.notes.md`; the `.gen.py` wrappers went with feature 449 T221); `legacy-hand-authored-pool/` the frozen hand-authored exhibits.

## The dev docs (load the one your task is in)

| doc | load it when |
|---|---|
| [`docs/guidance/engine/loop.md`](../../docs/guidance/engine/loop.md) | you are about to run the gate or a pool sweep, or deciding how much to re-run after a change |
| [`docs/process/map-work-checklist.md`](../../docs/process/map-work-checklist.md) | you add a kind of thing, a rule of placement, a check, a probe or a file the engine reads, change a page or the pool, or leave a decision open: the questions, each with the decision it holds |
| [`docs/guidance/engine/gate.md`](../../docs/guidance/engine/gate.md) | you add or change a check, write a check test, or waive a rule for one map |
| [`docs/guidance/engine/diagnostics.md`](../../docs/guidance/engine/diagnostics.md) | you are about to look at a drawn map: crop every region in one call |
| [`docs/guidance/engine/performance.md`](../../docs/guidance/engine/performance.md) | a gen or a check got slow (or "hangs"), or you are about to undo a time-for-memory trade |
| [`rust/gate/crates/pool/cache.md`](../../rust/gate/crates/pool/cache.md) | a map is drawn again, or not, and you do not see why, or you change how maps are drawn |
| [`docs/process/LEGACY_MAPS_FROZEN/`](../../docs/process/LEGACY_MAPS_FROZEN/CLAUDE.md) | you are about to touch a hand-drawn settlement map or convert one |
| [`docs/process/when-a-fix-fails.md`](../../docs/process/when-a-fix-fails.md) | a fix is not working and you are about to try another |
| [`docs/guidance/engine/decisions.md`](../../docs/guidance/engine/decisions.md) | you are about to build on a property of the engine nobody decided |
| [`docs/process/reviews.md`](../../docs/process/reviews.md) | you are about to launch a review check or write a feature's `## Occasions` |
| [`docs/guidance/maps/migration-plan.md`](../../docs/guidance/maps/migration-plan.md) | you draw or script a settlement map (read it first; update its status table when a conversion lands) |
| [`docs/guidance/engine/test-cost.md`](../../docs/guidance/engine/test-cost.md) | you are adding a test that rolls a map, or asking why the suite costs what it does |
| [`docs/guidance/engine/rust-code.md`](../../docs/guidance/engine/rust-code.md) | you write or review Rust: lint exceptions, function length, tests, constants, lists that repeat code |
| [`l7r/diagram/interactive/page-drawing.md`](../../l7r/diagram/interactive/page-drawing.md) | a page is slow, a merge or a hover is wrong, or you edit what the wet paddy's pop-up says |

Deferred engineering is filed as features; `make open-features` lists the open ones. The append-only run
records (run, perf, bypass and cohort logs) are the repository's store, `<git common dir>/l7r-records/`
(`/diagram/.git/l7r-records/`, which every tree shares), outside the tree (462 T595); their documentation is `docs/records/`.

## The always-on rules

**The goal they serve** (GM 2026-08-25, feature 133): *"iterations are expensive in terms of wall clock time. And if me asking for a
simple change results in half an hour of work being done when it should have only taken five minutes, then that limits the number of
changes that I can make in a single day."* And: *"This is a core motivation behind everything that we have done in the tooling, and
gating that exists for this repository. Every future session should keep this in mind as a project goal. both for the commands that
we choose to run and for the way in which we look for opportunities to improve our tooling and for how we interact with that
tooling."* The cheaper command that answers the question wins, and changes are batched so that one verification covers many. A
simple task that ran long is put to one of three causes - harder than expected, longer tests than needed, or more cycles than
needed (a small change, a long test, again) - and, where the cause is the tooling, the change to it is proposed.

**The loop** ([`docs/guidance/engine/loop.md`](../../docs/guidance/engine/loop.md))

- **Nothing runs outside make**: an engine entry point, a bare cargo or a foreign makefile is refused
  (`rust/guard/command_rules/src/guards/make_only_hooks.rs`; the gate's own binaries refuse a run outside make too, `rust/gate/crates/ci/src/ci/via_make.rs`;
  the Python's in-process check, `_invocation.py`, left with feature 449 T222). A refusal on correct
  work is a BUG in the guard to fix (it was always a MENTION mistaken for an INVOCATION).
- `make map MAP=pool/<tier>/<map>` draws one map - a hamlet, a generated compound or a hand sheet - through the generation cache
  (one Rust driver, `rust/gate/crates/pool/src/cache.rs`, feature 449 T221) and prints `CACHED` / `REGENERATED` (with why) / `FROZEN`
  ([`rust/gate/crates/pool/cache.md`](../../rust/gate/crates/pool/cache.md)). Iterate on that ONE map, `make quick` while iterating, `make rust-test CRATE=<dir>`
  for one crate's tests. The Python tests, their planner and the coverage floor over Python were deleted (feature 449 FR-001b, the GM 2026-11-10), and pytest with them (T213); `make done` runs once, backgrounded, never polled.
- **The cohort, by stage** (feature 386, the GM 2026-10-17): `make cohort` (the Rust driver, N seeds from SEED, each refusal or
  broken rule named) after each fix. The LANDING cohort (`make cohort-landing`, seeds 1-48 and the pinned rows, its record read by
  `scripts/gates/cohort-gate.sh` on a GATED push) is owed only at the port switch's `integrated` (feature 444 FR-023); at rust-only,
  the switch's state now, no landing owes it, and the target refuses - nothing writes its record since the Python driver was deleted
  (feature 449 T223).
- Never run a test BESIDE a running gate - two writers on the same pool maps is a source of false RED. The one exception is
  `make land`'s landing cohort (feature 405 T48): it writes no pool map, its rolls are no gate's, and its new record is unseen by
  the gate's tree check.
- Update the predictably-affected unit tests in the SAME edit as the engine change. **Cycle discipline**
  (GM 2026-08-26, feature 133 T10): re-read the WHOLE diff for convention misses before the first test run, fix everything a
  failing run lists before re-running, use the scaffold where one exists (`make task-add`, `make builder-brief`) and not a convention
  written by hand, and never write a number into a record that was not measured on the artifact, with the measuring tool where one exists.
- **A check before the fix** (GM 2026-08-10, opening eleven defects on the Shiro Daika capital: *"which all need to be
  fixed after we add new automated checks to catch these issues in the future"*): for each defect the GM names, write
  the check and the fix and run both together (494 T94), keeping the diagnosis in the failure message. Prove
  the check RUNS at every tier it should: an exact `scale == "city"` test once skipped 74 rules at the capital tier.
- **Derive, don't pin**: a feature defined by other geometry is computed from that geometry at draw time (a bank's
  bearing from the river at the wharf, a well grid from the streets that cross the quarter), and its check measures the
  CURRENT geometry, both bounds. A pinned coordinate fails silently once the river moves (GM 2026-08-10: *"the angle of
  the river changed slightly, but the angle of the granaries did not"*).
- **Did the wave move a map?** `make map` ends by saying whether the map's drawing (the generation cache's artifacts) differs
  from HEAD's, and `make maps-moved` says it of every live map (feature 429; 449 T230): HEAD's drawing is the mirror's
  render-sync one, so a map whose HEAD inputs are not the mirror's (a local commit of `rust/` or of its spec) is NOT COMPARED,
  never unchanged. Record that, never a scratch copy, which a test or `make map` may already have regenerated (feature 328
  wave 68 recorded Sawada unchanged after its board moved 76 degrees).
- **No engine edit in the tree a running map review reads** (the `engine_freeze_hooks` guard, feature 429): a review's verdict is
  keyed to the engine it read. One reading its own review tree (`/diagram/.worktrees/review`, 451 T164) leaves every other tree
  free (451 T175); one naming no tree freezes every tree the session owns, and a roll freezes the tree it runs in, so draft a fix
  outside it until they have returned.
- **Deleting a repair step** is measured on a fresh block rolled BEFORE the change, seed by seed
  (`make cohort N=48 SEED=<that block's first seed> FRESH=0 JOBS=3`), bisecting any new failure: the landing cohort's
  fixed seeds passed feature 417 T41's deletion while a fresh seed regressed.
- **A CPU-time bound in a test** inflates 2-4x under load on this hybrid CPU: scale it by a calibration loop, never a hard-coded figure.
- **Time is the goal of performance work, calls the measure** (feature 435, the GM 2026-10-27: "timings are not a gate, but improving timings is the goal of any performance improvement ticket"): plan a speed change
  with `docs/process/performance-checklist.md` (`make task-add ... PERF=1`) - where the time goes, whether it removes work or only
  moves it (inlining, merging, writing a builtin out lowers the count, not the time), its growth with size - and read
  a before-and-after timing as evidence, never as a gate.
- **Counted work is the measure, timings only recorded** (feature 427 T03, the GM 2026-10-26: "keep recording the timings, but
  completely stop using timings as a gate on anything ... the call counts themselves are the thing that we are gating on"): the
  Rust stages' counted operations, `make work-budget` (a hamlet stage) and `make budget-sheets` (a Mode A stage), against their
  budgets (feature 443). The Python call-count bookends (`make perf`, `perf-report`, `perf-review`, `perf-profile`, the
  perf-explain family) counted the Python engine and went with it (feature 444 T39); their names left the Makefile with
  feature 449 T223.

**Placement** ([`docs/process/map-work-checklist.md`](../../docs/process/map-work-checklist.md) asks these in the plan)

- `MAP_RULE_KEPT_BY_ITS_PLACER`: the placer asks each rule's one test of a candidate before placing it; nothing is repaired after.
- `ROOM_GIVEN_BEFORE_PACKING`: no candidate passes, so give more room; never a relaxed rule or a refused map.
- `PLACEMENT_STAGE_ORDER`, `HOMESTEADS_PLACED_BEFORE_LANES`: water and fields, houses, then lanes. Most "wrong geometry" is wrong order.
- `NEW_KIND_NAMES_ITS_KEEPOUTS`: a new kind of thing says in one place what it may lie over.
- `CLEARANCE_JUDGED_BY_FOOTPRINT`: a gap is measured between recorded outlines, never centers, and no average stands in for the nearest thing.
- A roll is seeded by the map's seed and the knob's name (`rust/phases/src/pyrand.rs`). That is practice and not a rule: the GM,
  2026-09-08: *"I am actually okay with an upstream change in the number of random draws moving a map"*.

**The gate** ([`docs/guidance/engine/gate.md`](../../docs/guidance/engine/gate.md)) - **a rule about a map is a test of the placer that makes it**
(feature 166): a seat a placer decides is its unit test; a property of a FINISHED map is a check in
`rust/phases/src/driver/check.rs`, which `make cohort` runs on every seed; placement and its test import the same predicate.

**Diagnostics** - `DIAGNOSTIC_OBSERVES_NEVER_RESTATES`: a probe prints the engine's own answer. Read geometry from the map's
record, not by running a generator again.

**Performance** ([`docs/guidance/engine/performance.md`](../../docs/guidance/engine/performance.md))

- Every slow gen profiled here was *a per-candidate scan of geometry that does not change during the scan*: build the
  blocked ground ONCE and ask it per candidate (`OVERLAP_SCAN_INDEXED_ONCE`; the shapes: `docs/process/performance-checklist.md`).
- **Maps may ALWAYS change for speed** (GM 2026-09-30: *"They do NOT need to remain identical in output"*; 2026-10-18:
  *"anytime we are trying to make things faster, it's always okay for maps to change, so long as the changes don't violate
  our research findings"*), held to the rules and the research claims, rather than to byte-identity. A slow CHECK is INDEXED, never coarsened. Trust the A/B against HEAD, not cProfile's seconds.
- **So may any port or change** (GM 2026-11-18, `docs/process/feature-work/part-2.md`: *"remove any references to things needing to be bitwise
  identical or anything like that as an exactness standard"*): an output may differ so long as everything works - tests pass,
  callers get their job done, research claims hold - a drawn output must pass its checks, a ported check must still do its job (red fixtures fail, good sheets pass). The same code and
  seed still give the same map (reproducibility is not this standard).
- **Some slowness is bought memory** (GM 2026-10-05): read `docs/guidance/engine/performance.md` "Time traded for memory" before
  undoing one; the RAM each undo costs goes to the GM.

**The pool** - `LEGACY_MAPS_FROZEN`: its 19 hand-drawn settlement maps are exhibits, never drawn again; the fix for one is
conversion. `ONE_MAP_PROVEN_BEFORE_MANY`: a cohort of seeds is a stronger test than one map, and a seed that passed before your
change and fails after it is a REGRESSION.

**A fix that FAILED is recorded at the point of change** (as the hamlet generator's modules record their dead ends), so
a later session does not re-try it. **Before you build on a property of the engine, check whether anyone DECIDED it**
([`docs/guidance/engine/decisions.md`](../../docs/guidance/engine/decisions.md)); a decision left open
carries its sketch (`PLAN_LINTED_BEFORE_REVIEW.open_decision_sketched`).
