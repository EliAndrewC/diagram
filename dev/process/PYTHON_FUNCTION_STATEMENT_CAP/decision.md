# PYTHON_FUNCTION_STATEMENT_CAP: no Python function past 100 statements

## The decision

A Python function past 100 statements, ruff's count, failed the gate and the push, the refusal naming both ways out: split it, or a reasoned suppression on its `def` line. The GM, 2026-10-10. The record of his words: `specs/370-function-length-gate/request.md`. Retired: `scripts/gates/check-function-cap.py` was deleted with the Python checks (feature 449 T78, ad8097a50b), no Python is left, and no file under the citation reader's roots runs the check (the `"function-cap"` arm of `rust/gate/crates/tree/src/checks.rs`'s path table runs nothing).

## Its guards

| rule | mechanism |
|---|---|
| a function past **100 statements** (ruff's count, `PLR0915`) fails, on the gate AND at every push (the GM 2026-10-10: *"Please go with 100"* - the second most common value on GitHub, 131 of 1,209 repositories, and the most common chosen over the default 50; `specs/370-function-length-gate/research.md` R1). Held over `l7r/`, `tests/`, `scripts/`, `pool/` and `tests/hooks/` with the ROOT config pinned, so the fence's formatting excludes and a nested `ruff.toml` cannot lift it. The refusal PRINTS both ways out: split it into parts at module or class level (a nested function counts in its parent), or `# noqa: PLR0915 <why the body must remain one>` on the `def` line, three words or more - and refuses a reasonless or misplaced suppression, a bare `# noqa` on a `def` line, a file-level `# ruff: noqa` / `# flake8: noqa` naming the rule or bare, and any ruff `*ignore*` setting naming it | [`scripts/gates/check-function-cap.py`](../../../scripts/gates/) `--selftest` then the check, FIRST in `make static` and `make quick` (so its message is read, not ruff's bare one) and in `sync-with-main.sh` at push - a push of `tests/` or `scripts/` alone takes the DIRECT route and runs no gate; `tests/tooling/test_function_cap.py` proves each rule fires |
