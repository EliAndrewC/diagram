# The Rust tooling inventory - every Python-only check, and what it becomes in the Rust phases (feature 443 FR-011)

Load this file when: you add a check, hook, gate or make target that reads `.py` files or Python's syntax tree (`make rust-tooling`
refuses one with no row here), or you plan the language decision (feature 444's step 5).

The shape assumed (the design the GM approved on 2026-10-28, `F443/request.md` section 7): Rust holds only
the rebuilt phases, compiled into one extension module Python imported (PyO3, built by maturin, until feature 444 T39 deleted the doors); the driver and `STAGES`, the
manifest, rendering and the interactive page, the pool's `.gen.py` scripts, the tools and the pytest suite stay Python. So a check
that reads only the tooling's own Python, or the parts that stay Python, is `unchanged`; one that reads the engine's stage code is
ported, partly ported, rewritten or dropped.

`make rust-tooling` (a step of `make hooks-test`, `l7r-gate check rust-tooling`) lists every tracked file outside `specs/`,
`research/`, `dev/` and the pools that imports `ast`, `tokenize`, `inspect` or `symtable`, calls `compile(` or reads `.py` files,
and every Makefile target whose recipe runs ruff, pyrefly, pytest, coverage, testmon or vulture or globs `*.py`; it fails on any
that no row's KEYS name (a path, a glob, or `make <target>`). **Before the first Rust phase lands**, every row marked one for one,
partial or rewritten is proven to fire on a Rust fixture (the design's section 7; carried to feature 444's step 5, the language
decision).

| check | today (Python) | in the Rust phases | fate | keys |
|---|---|---|---|---|
| lint | ruff | clippy, all and pedantic, warnings refused | one for one | `make static` `make quick` `make done` `make format` |
| format | ruff format | rustfmt | one for one | `make format` |
| types | pyrefly | the Rust compiler, which is stricter | dropped, replaced by the compiler | `make static` |
| function cap | PLR0915 and `check-function-cap.py`, 100 statements, a suppression says why | clippy `too_many_lines` (100 lines); `#[expect(lint, reason = "...")]` and `allow_attributes_without_reason` | one for one, counts lines | `scripts/gates/check-function-cap.py` `make builder-checks` (477 T677: its no-compile function-length check over a delta's changed fns) |
| file cap | `l7r-gate check file-scale`, 1,000 raw lines | the same check, reading `.rs` | one for one | `rust/gate/crates/checks/src/checks/file_scale.rs` |
| the engine-freeze guard's two questions | `engine_edit.py`, `delta.is_engine` and `l7r-gate stamp`'s AST identity | gone with phase 2's ports of those two, in-process | unchanged | `rust/gate/crates/plan/src/plan/engine_edit.rs` |
| tool signals | `check-tool-signals.py`, every tool's usage-log call read from `scripts/` and the Rust guards | the same script, reading both | unchanged | `scripts/gates/check-tool-signals.py` |
| duplicate top-level definitions | `check-duplicate-defs.py` | the compiler refuses them | dropped, replaced by the compiler | `scripts/gates/check-duplicate-defs.py` |
| coverage and its floors | 100% line coverage, the floors, the gate's phases | `cargo llvm-cov --fail-under-lines 100`, plus the Rust lines pytest reaches through the extension | one for one; no exclusion (`COVERAGE_FLOOR_FULL.nothing_marked_out`) | `make done` `make test` `make tooling` `make cov-file` `make claims-coverage` `make soak` `make durations` |
| changed modules' coverage | `make cover-changed` | llvm-cov per changed `.rs` file | one for one | `scripts/gates/cover_changed.py` |
| the coverage exemption of the Python the port replaces (feature 448) | `docs/settings/coverage-exempt.json` and its reader | none: no Rust file is ever exempt, and the record shrinks to nothing as the phases land | unchanged | `rust/gate/crates/tree/src/exempt.rs` `make coverage-exempt` |
| the process reviewer's coverage check (479 T04) | none: its recipes run `l7r-gate reviews coverage-bundle` and `coverage-checked`, which the scan's `coverage` word matches, and read no Python or coverage tool | the same Rust subcommands | unchanged | `make coverage-bundle` `make coverage-checked` |
| the change-selected tests | `quick`'s testmon selection, the gate's incremental plan and its preflight | cargo rebuilds and re-tests the changed crate; pytest's selection covers the Python callers | partial | `make quick` `make test-file` `make page-check` `l7r/diagram/ci/incremental.py` `l7r/diagram/ci/gate_config.py` `scripts/gates/preflight.py` |
| the docstring-blind code id | `codeid`, `gate-stamp`, the cache's engine hash, the delta's engine test, the land route | a hash of the Rust token stream without comments; the built extension added to `gencache.engine_files()`; `.rs` an engine path | rewritten | `rust/gate/crates/core/src/codeid.rs` (`scripts/gates/codeid.py` deleted by feature 449 T247; a `.py` file's id its blob id since) `rust/gate/crates/tree/src/stamp.rs` `l7r/diagram/pipeline/gencache.py` `l7r/diagram/pipeline/rollcache.py` `l7r/diagram/pipeline/render_cache.py` `l7r/diagram/ci/delta.py` `l7r/diagram/ci/state.py` `scripts/land.py` |
| research claims | `Research:` in docstrings, the claims index, gate, bundles, triage, carry, stale figures, `make tunables`, `make open-questions` | the same section in the `//` comments directly above an item (one comment form, 477 T576); a new reader (the `syn` parser) writes the same index | rewritten reader; the process unchanged | `rust/gate/crates/claims/src/claims/` (`l7r-gate claims`, `tunables`; feature 449 T82, its `.py` half behind `scripts/bundle_door.py`) `l7r/diagram/tools/claims.py` `scripts/record/claims*.py` `scripts/record/tunables.py` `rust/gate/crates/registry/src/open_questions.rs` (`make open-questions`, feature 449 T149) |
| the placement-stages page | `STAGES` and `Steps:` docstrings | unchanged for the stages (the thin Python functions stay); a Rust step read through the doc-comment reader | partial: the steps' reader is new | `l7r/diagram/tools/placement_stages.py` |
| cache audit | mutate a literal, compare sweeps | the same audit, mutating `.rs` and rebuilding | one for one, slower | `l7r/diagram/tools/cache_audit.py` |
| dead closure | `make dead-closure` | the compiler's dead-code lint, refused, for private items; the script for the rest | partial; the script and `make dead-closure` deleted by feature 449 T158, no Python left to read | `l7r-gate rust` |
| the overlap census | per-call comparison counts of each check, from the engine's Python | the work-budget counters, which count inside Rust | replaced | `l7r/diagram/tools/overlap_census.py` |
| the work-budget audit bundle | the stage's modules copied for MODE AUDIT | the stage's `.rs` modules beside its thin Python function | one for one | `rust/gate/crates/trials/src/measure/work_budget_bundle/code.rs` (`l7r-gate work-budget-bundle`, ported from `work_budget_bundle.py` by feature 449 T134; `--sources`, which `scripts/gates/phase_sources.py` runs) `scripts/gates/phase_sources.py` |
| the make-only guard | the hook refuses a bare interpreter; `_invocation.py` refuses in-process use | the hook also refuses a bare `cargo`; the extension refuses use outside make | one for one | `rust/guard/command_rules/src/guards/make_only_hooks.rs` `pair-hooks` `make rust-test` `make hamlet` `make cohort` `make work-budget` `make rust-compiles` `make crate-split-build` |
| the engine-freeze guard | an engine `.py` edit while a map review runs | `.rs` an engine path | one for one | `rust/guard/run_state/src/guards/engine_freeze_hooks.rs` |
| a wording-only change, a held feature's paths | `wording.py` and `plan_hold.py` read which paths are code | `.rs` code | one for one | `scripts/gates/wording.py` `scripts/gates/plan_hold.py` |
| the counters change no output | `counters_inert.py` rolled one seed with the counters and under `python -O` and compared the manifests | the crate's tests with the `counters` feature compiled out (`l7r-gate rust test-no-counters`): their expected values are the same in both builds | replaced (feature 444 T39: the Python roll deleted) | `make counters-inert` |
| the interactive classes and their modal checks | the class docstrings read by `inspect`; entry and modal owed, bundles, conditions | the bundles are Rust (449 T88); the registry, its modal files' reader, the conditions, the choices and `entry_owed` are Rust since 449 T149 (the `registry` crate; the modal text in its Markdown files since feature 319), the Python classes kept, frozen, for the page writer and the Mode A sheets until S7-S11 | unchanged | `rust/gate/crates/registry/` `rust/gate/crates/owed/src/record/entry.rs` `l7r/diagram/interactive/classes/_base.py` `l7r/diagram/interactive/conditions.py` `rust/gate/crates/bundle/src/record/bundle/depiction.rs` |
| the record's build | `record_build` keyed to the registry and its Python | Rust since feature 449 T148: the stamp keyed to the record's files, the glossary's JSON and the building program | the record check's pass kept by its inputs (`tools::site::kept`) | `rust/gate/crates/research/src/record/site/write.rs` |
| the tool yield | `make tool-yield` reads the tools' own files | unchanged: the same reading, in Rust since feature 449 T120, its inventory (`core`'s `measure::tool_inventory`) shared with `l7r-gate check tool-signals` | unchanged | `rust/gate/crates/measure_session/src/measure/tool_yield.rs` `rust/gate/crates/measure_session/src/measure/fix_yield.rs` `rust/gate/crates/core/src/measure/tool_inventory.rs` `make tool-yield` `make fix-yield` |
| this inventory's check | `make rust-tooling` reads the tree for Python readers | the same check, its patterns extended to readers of `.rs` (`syn`, `*.rs`) | one for one | `rust/gate/crates/checks/src/checks/rust_tooling.rs` |
| the pytest suite | tests that read source (`ast`, `inspect`) or glob `*.py`: the surface guards, the namespace portion, the hooks' and tools' tests | unchanged for the Python they read; a test of a stage's own source moves with the stage to its Rust tests (`#[cfg(test)]` in their own file) | partial | `tests/**` `make hooks-test` |
| the Rust stage gate's landing record | none: feature 386's landing cohort judged the whole pipeline | `cohort_gate.py` `rust_refusal` reads `rust/phases/src/*.rs` to see whether a Rust stage exists and asks for a clean `make rust-gate` record on the engine, `rust_landing` reads a `rust/` delta as a Rust-stage landing; `tools/rust_gate.py` rolls the Rust stages alone (feature 444 amendment 5, FR-019) | rewritten | `scripts/gates/cohort_gate.py` `make rust-gate` |

## Proven on the fixture (feature 444 T17)

The rows proven, and what is not yet proven, are in [rust-tooling/proven.md](rust-tooling/proven.md) (moved there by 500 T13).
