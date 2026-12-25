# `rust/guard/` - the crate's surface, binary and suite tooling

These are the rows of the guard crate's file table for the crate's own files outside `shared/` and `src/guards/`, split out of
`rust/guard/CLAUDE.md` (481 T04) so that the whole table is not attached to every agent that reads a file under `rust/guard/`.
The index, [`../CLAUDE.md`](../CLAUDE.md), is attached with this part. It lists every part and holds
the crate's preamble, the one-entry-a-line rule and how the suites run.
A path a row names bare is under `rust/guard/`, not under this `guide/` folder.

| file | look here when |
|---|---|
| `src/lib.rs` | the crate's surface: `guards()` in their fixed order, `cli` - the command line (`<event>`, `--only`, `--idle-tests`, `--agent-stall`, `--stall-watchdog`, `--scratch-sweep`, `--finished-run`, `--builder-status` (451 T193), `deps`, `trace`, `bench`, `--self-check`, `--version`) |
| `src/suite_tools/` | the suites' own tooling (T050): `l7r-guard deps` (which suites a change makes stale; `--check`, `deps/check.rs`, the derivation held to the real tree, a step of `make static`; `--own`, `deps/own.rs`, the suites whose hook's own sources a delta changed - the correctness tier's `make hooks-changed`, 461 T182), |
|  | `trace` (what a suite read), |
|  | `bench` (the frozen window replayed through a guard), |
|  | `pylex` (what a Python file imports and quotes, in `shared/base/src/suite_tools/`, 451 T58), |
|  | `messages` (`suite_tools/messages.rs`, 451 T170: every message a suite renders through `protocol::keep` held to its kind's budget and to a verdict in `docs/records/guard-messages.tsv`, `make guard-messages`); |
|  | `src/guards/case_tables.rs` the four guards' shared case tables, run by `tests/hooks/guard-cases.sh` |
| `src/main.rs` | the binary: prints `cli`'s reply and exits with its code |
| `src/stop_budget.rs` | the Stop's guards together held under `timing::STOP_BUDGET_SECS` (one second, the GM 2026-12-16), computing and waiting together, by hand alone, run as a process of their own over a coordinator's world in small (477 T648; test-only) |
