# `rust/gate/crates/trials/` - the `trials` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `trials` | `measure model-trial`, `subagent-cache`, `depiction-replay` (T88), `popup-rounds`, `work-budget`; | core, owed, pool, tree |
|  | `record agent-census`; the work budget's own tools (T134): `l7r-gate work-budget-bundle` (`work_budget_bundle.rs`: the derivation's checks `derivation.rs`, the audit's reading of the code `code.rs`, a Python module read as `ast.parse` reads it `pyast/`; `stage_sources`, which `make task-start` asks in process since T131, and `--sources`, its command form) and `l7r-gate budget-change` (`budget_change.rs`, the rules `budget_change/rules.rs`: the one writer of `docs/settings/work-budget.json` and its log); a run file carries `meta.code`, `tree`'s key of `HAMLET_READS` (which the ratchet keys its counts on too), and the audit bundle reads only the newest run of the tree's code (T259) |  |
