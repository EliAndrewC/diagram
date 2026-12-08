# GATE_PREFLIGHT_FIRST: the gate begins with its cheap checks, and no green stands on a tree that moved

## The decision

The gate runs the checks that cost seconds first - the derived files, the record, its pointers, `make quick` and the changed engine lines a quick test runs - and gives no green when a tracked file or HEAD moved while it ran. Feature 375 (FR-004), from 372's wave 106, which went red about six times on causes a cheap check finds. Labeled a convention: the row quotes no ruling of the GM's.

## Its guards

| rule | mechanism |
|---|---|
| THE PREFLIGHT AND THE TREE CHECK (feature 375, FR-004; 372's wave 106 went red about six times on causes a cheap check finds): `make done` begins with the derived files, the record, its pointers, `make quick` and the changed engine lines a quick test runs (stopping on a line off the hamlet path), ahead of the verified-done reuse; and no green when a tracked file or HEAD moved while it ran | `scripts/gates/preflight.py`, the `done` target; `tests/tooling/test_preflight.py`; `m:preflight-cost` |
