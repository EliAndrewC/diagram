# The engine guidance, sorted (T29, 2026-12-22)

`docs/guidance/engine/`: 24 files, 2,616 lines, in 301 rows, each file from its first line to its last, measured 2026-12-22 (by script). Nothing has moved. The rows are in
six parts, a table a source file; the 23 new decisions, with the standard's three answers, are in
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
| decision, new | 115 | part of one of the 23 new decisions, named under "goes to" |
| decision, joins | 16 | a rule that belongs to a process decision which already stands |
| reference | 85 | moves to the file named: beside what it describes, or into a decision's own reasons or history |
| dead | 85 | describes what is gone, or is a heading, a pointer or a second copy of what stands elsewhere; deleted |

**Notes**: `waits`, the decision it joins or explains is still to be converted; `ruling`, at odds with a ruling of the GM's, to be put
right as it moves; `mode`, worded by a mode, to be reworded.

**New homes**: four of the files named do not exist yet - `docs/process/when-a-fix-fails.md` (to be named from the approach checklist's part
B), `docs/process/rust-code.md`, `rust/gate/crates/pool/cache.md` and `rust/gate/crates/checks/rust-tooling.md`.

## At odds with a ruling of the GM's

- `loop.md` 26-28: it scores by time; counted work is the measure since 2026-10-26 and 27 (features 427, 435)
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
- `cache.md` 78-84: line 82
- `gate.md` 87-91: lines 87, 89 and 92
- `pool.md` 7-22: lines 14 and 16
- `pool.md` 42-54: line 44
- `placement/part-1.md` 5-11: line 7
- `rust-tooling.md` 19-50: line 45
- `performance/part-2.md` 59-76: line 66

## Decisions still to be converted, and the rows that wait

- `GATE_RUNS_WHOLE_SUITE`: `loop.md` 64-68, `loop.md` 76-88
- `REVIEW_ON_GREEN_GATE`: `loop.md` 106-111
- `TASK_APPROACH_ANSWERED`: `decisions.md` 8-27, `decisions.md` 29-35
- `GM_REVIEW_AFTER_LANDING`: `gate.md` 204-209
- `TOOL_CALLS_BATCHED`: `diagnostics.md` 77-86
- `FILE_LINE_CAP`: `rust-code.md` 56-70

## The programs that name a file

These are T66's to move; every file not in this table is T44's.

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
(`COVERAGE_FLOOR_FULL`). `.tooling/templates/plan-template.md` names `loop.md`, `interactive-page.md`, `rust-code.md`,
`performance/part-1.md` and `placement/part-3.md`.

## How the coverage was checked

A script read each table's line ranges against its source file: every line that is not blank falls in a row (a lone `---` aside), no two rows
overlap past a shared line, no range runs past its file, and no file under the folder is without a table. It found nothing left out on
2026-12-22. It also found each standing decision and each rule a row joins in `docs/process/`.
