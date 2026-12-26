# The engine guidance, sorted (T29, 2026-12-22)

`docs/guidance/engine/`: 24 files, 2,616 lines, in 313 rows, each file from its first line to its last, measured 2026-12-22 (by script). T44 has moved its files (below); T66 the rest. Corrected
by T35 on the findings of [`readings/guidance-a-1.md`](../readings/guidance-a-1.md), and by T36 on those of [`readings/guidance-2.md`](../readings/guidance-2.md). The rows are in six parts, a table a source file; the
26 new decisions, with the standard's three answers, are in
[decisions.md](guidance-engine/decisions.md).

| part | source files |
|---|---|
| [1](guidance-engine/part-1.md) | `CLAUDE.md`, `loop.md`, `decisions.md`, `cache.md` |
| [2](guidance-engine/part-2.md) | `gate.md`, `diagnostics.md` |
| [3](guidance-engine/part-3.md) | `interactive-page.md`, `pool.md`, `test-cost.md` |
| [4](guidance-engine/part-4.md) | `placement.md` and its three parts, `rust-code.md` |
| [5](guidance-engine/part-5.md) | `rust-tooling.md` and its part, `performance.md` and its three parts |
| [6](guidance-engine/part-6.md) | `lessons.md` and its three parts |

## How to read a row

**Lines** are those of the source as it stood on 2026-12-22. Two rows that meet inside one line both name it. **Kind** is one of:

| kind | rows | what it means |
|---|---|---|
| decision, new | 123 | part of one of the 26 new decisions, or of one another list answers, named under "goes to" |
| decision, joins | 18 | a rule that belongs to a process decision which already stands |
| reference | 86 | moves to the file named: beside what it describes, or into a decision's own reasons or history |
| dead | 86 | describes what is gone, or is a heading, a pointer or a second copy of what stands elsewhere; deleted |

**Notes**: `waits`, the decision it joins or explains is still to be converted; `ruling`, at odds with a ruling of the GM's, to be put
right as it moves; `mode`, worded by a mode, to be reworded.

**New homes**: four of the files named do not exist yet - `docs/process/when-a-fix-fails.md` (to be named from the approach checklist's part
B), `docs/process/rust-code.md`, `rust/gate/crates/pool/cache.md` and `rust/gate/crates/checks/rust-tooling.md`.

## At odds with a ruling of the GM's

- `loop.md` 26-27: it scores by time; since 2026-10-26 and 27 (features 427, 435) time is the goal and refuses nothing, and the count of
  work is what refuses
- `loop.md` 106-111: "refuses either alone" is over; the gate runs as typed since 2026-10-12
- `gate.md` 91-93: "before any plan ships"; owed on occasion alone
- `performance/part-1.md` 54-69: "Never coarsen" is over for a placer since 2026-09-30
- `performance/part-1.md` 86-106: lines 99 to 101 call any drift a fault; that ended on 2026-11-18
- `performance/part-1.md` 113-117: it says `git stash`; the baseline is a detached tree
- `lessons/part-1.md` 15-40: both are repairs of a placed map, which the GM ended on 2026-10-24
- `lessons/part-2.md` 20-26: `setsid` is refused by `NO_POLLING.untracked_runs`
- `lessons/part-2.md` 29-33: failures excused by a pin; no known regression stands
- `lessons/part-2.md` 52-67: advice on a repair, which the GM ended on 2026-10-24
- `lessons/part-3.md` 11-14: "least bad" is over; nothing fits means more room (2026-10-12)

## Worded by a mode

- `cache.md` 49-58: lines 54 and 57
- `cache.md` 82-84: line 82
- `gate.md` 87-91: lines 87, 89 and 92
- `pool.md` 7-22: lines 14 and 16
- `pool.md` 42-54: line 44
- `placement/part-1.md` 5-11: line 7
- `rust-tooling.md` 19-50: line 45
- `performance/part-2.md` 59-76: line 66

## The GM's words with no record

Each was searched for in the `request.md` and rulings files under `specs/` and in `docs/gm-rulings/`, and is in none. Each goes whole into a
dated rulings file of this feature before its row moves, a dead row's too:

| passage | opens | file |
|---|---|---|
| `test-cost.md` 11-14 | "our project has gone through a phase in which for a long time" | `rulings-2026-08-26.md` |
| `test-cost.md` 24-26 | "not based on any real evidence in this case", and "we might reach a point" | `rulings-2026-08-26.md` |
| `test-cost.md` 57 (its row is dead) | "the laptop runs several sessions at once" | `rulings-2026-08-26.md` |
| `performance/part-1.md` 43-44 (missed here, found by T66's review) | "can go from very low to very high very quickly" | `rulings-2026-10-04.md` |
| `placement/part-3.md` 47 | "I also approve the new principle for the constitution" | `rulings-2026-10-25.md`; feature 417's `research.md` alone has it |

`lessons/part-2.md` 101 needs none: his sentence stands whole in `F158/request.md` 31-34, "reducing the size of a
test fixture settlement", which the lesson quotes with one word changed.

Two more are quoted with no speaker, and no record names one: `loop.md` 40-41, "Just remembering to do the right thing always is much worse",
and `test-cost.md` 21-22, "paying the price of that type of test". They move as this project's words, never as his.

## Corrected in the same move

`l7r/diagram/tools/CLAUDE.md` 38, 42 and 46-47 tell the reader to use `open_seat` and `why_placed`, both gone, and send them to
`diagnostics.md`. T44 corrects those lines as it deletes the rows. The file's shared rule, which holds
`DIAGNOSTIC_OBSERVES_NEVER_RESTATES`, stays.

## Decisions still to be converted, and the rows that wait

- `GATE_RUNS_WHOLE_SUITE`: `loop.md` 64-68, `loop.md` 76-88
- `REVIEW_ON_GREEN_GATE`: `loop.md` 106-111
- `TASK_APPROACH_ANSWERED`: `decisions.md` 8-27, `decisions.md` 29-35
- `GM_REVIEW_AFTER_LANDING`: `gate.md` 204-209
- `TOOL_CALLS_BATCHED`: `diagnostics.md` 77-86
- `FILE_LINE_CAP`: `rust-code.md` 56-70

## The programs that name a file

These are T66's; every file not in this table was T44's.

| file | named by |
|---|---|
| `gate.md` | `rust/gate/crates/checks/src/checks/documents/docs_mechanism.rs`, by path; it would walk `gate/*.md` were the file split; a comment in `rust/gate/crates/checks/Cargo.toml` |
| `rust-tooling.md`, `rust-tooling/proven.md` | `rust/gate/crates/checks/src/checks/rust_tooling.rs`, which reads both, and its tests |
| `rust-tooling.md` | a test's data in `rust/gate/crates/lane_base/src/attribute/tests/located.rs`; comments in the `Makefile`, `clippy.toml`, `rust/gate/crates/rustc/src/rustc.rs`, `rust/gate/crates/trials/src/measure/work_budget_bundle/code.rs`, `tests/fixtures/rust/fixture/Cargo.toml` |
| `rust-code.md` | printed by `rust/gate/crates/checks/src/checks/file_scale.rs` and the `Makefile`; comments in `rust/gate/crates/cohort/src/make_docs.rs`, `tests/hooks/test-clone-sync-hooks.sh` |
| `test-cost.md` | printed by `rust/guard/command_rules/src/guards/guard_file_hooks.rs`; held by its tests and `tests/hooks/test-guard-file-hooks.sh` |
| `performance.md` | a test's data in `rust/guard/shared/queue/src/builder_queue/policy/tests/held.rs` |
| `performance/part-1.md` | research claims in `rust/phases/src/field/landuse.rs` and `rust/phases/src/field/polder/creeks.rs` |
| `loop.md` | a comment in `rust/gate/crates/pool/src/maps.rs` |

Two files carry a process citation, so `make process-refs` writes their paths: `loop.md` (`EXPENSIVE_RUN_NOT_REPEATED`) and `rust-code.md`
(`COVERAGE_FLOOR_FULL`). `.tooling/templates/plan-template.md` names `loop.md` and `placement/part-3.md`.

## Where each passage stands (T44, 2026-12-23)

Every row of `decisions.md`, `cache.md`, `diagnostics.md`, `interactive-page.md`, `pool.md`, `placement.md` and its parts, `lessons.md` and
its parts, and `performance/part-2.md` and `part-3.md` stands where its "goes to" says, a dead row deleted, but for these:

- **Held where it was**: `diagnostics.md` 77-86. It waits for `TOOL_CALLS_BATCHED` to be converted, and is now all that file holds.
- **`decisions.md` 8-35**, held for `TASK_APPROACH_ANSWERED`, joined it as `property_traced` once it was converted (526 T92,
  2026-12-24), and the file is gone.
- **Beside the file named, not in it**: the rows for `l7r/diagram/interactive/CLAUDE.md` are in `page-drawing.md` in that folder, because that
  file is past the size bar and may only shrink. It points there.
- **`docs/guidance/engine/CLAUDE.md`** keeps the lines of the files that stay; the rest of its lines are gone.
- **`pool.md` 56-59** is said already by `DEFECT_IS_WRONG_OUTCOME.difference_stands`, so nothing was added there.
- **`placement/part-1.md` 45-62**: all of it is in `rust/parked/CLAUDE.md`, the stages never written in Rust named as such.
- **Two research pages still name `docs/guidance/engine/placement.md`**, `0029-farmhouses-minka.drawing.html` and
  `0246-how-our-maps-lay-a-clustered-settlements-lanes.drawing.html`, in a note each. A documentation tree's hand-in takes no `.html`.
- **Joined to a decision that T43 landed first**, under its name and not the one the row gives: `GAPS_MEASURED_FROM_FOOTPRINTS` is in
  `CLEARANCE_JUDGED_BY_FOOTPRINT`, `KIND_DECLARES_ITS_OVERLAPS` in `NEW_KIND_NAMES_ITS_KEEPOUTS`, `ROOM_BEFORE_PACKING` in
  `ROOM_GIVEN_BEFORE_PACKING`. Of `LEGACY_MAPS_FROZEN`'s rows, `pool.md` 70-79 is in `NEW_RULE_LANDS_IN_GENERATOR`; of
  `PLACEMENT_STAGE_ORDER`'s, houses before lanes is in `HOMESTEADS_PLACED_BEFORE_LANES`.
- **The GM's words of `placement/part-3.md` 47** are in `rulings-2026-10-25.md`.

## Where each passage stands (T66, 2026-12-26)

Each row of the files the programs name stands where its "goes to" says, a dead row deleted, but for these:

- **Joined to a decision landed since the sorting**: `RUST_FUNCTION_LINE_CAP` is `FUNCTION_SPLIT_BY_STEPS`; `RENDER_TIME_TRADED_FOR_MEMORY` is
  `MEMORY_BOUGHT_WITH_TIME`, whose `why.md` has the table; `TOOLING_TESTED_ON_REAL_THING` is `TESTS_DECIDE_ON_VALUES.shell_suite_real`;
  `GAPS_MEASURED_FROM_FOOTPRINTS` is `CLEARANCE_JUDGED_BY_FOOTPRINT`; `KIND_DECLARES_ITS_OVERLAPS` is `NEW_KIND_NAMES_ITS_KEEPOUTS`.
- **Said already by the decision its row joins**, so nothing was added: `loop.md` 26-27, 47-62, 64-74, 106-111; `gate.md` 91-93, 204-209,
  226-228; `performance/part-1.md` 5-22, 54-84; `diagnostics.md`, which `TOOL_CALLS_BATCHED.regions_together` holds.
- **`loop.md` 19-24** was in `rust/gate/crates/pool/cache.md` already, and **`performance/part-1.md` 171-194** is, for what outlived the
  Python code, in `rust/parked/CLAUDE.md` and the shapes of `docs/process/performance-checklist.md`.
- **`gate.md`'s place in `docs_mechanism.rs`** is taken by the card of `MAP_RULE_KEPT_BY_ITS_PLACER`, which most of its rows joined.
- **`rust-code.md` 56-70** is in the reasons of `FILE_LINE_CAP`, which the length check's refusal now names.

## How the coverage was checked

A script read each table's line ranges against its source file: every line that is not blank falls in a row (a lone `---` aside), no two rows
overlap past a shared line, no range runs past its file, and no file under the folder is without a table. It found nothing left out on
2026-12-22. It also found each standing decision and each rule a row joins in `docs/process/`.
