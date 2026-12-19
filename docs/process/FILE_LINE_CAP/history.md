# FILE_LINE_CAP: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T12 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/process/guards/06-guard-table.md` at 4a1c5b85e1, its relative links rewritten for this directory: the row opening "a Python file past **1,000 raw lines** fails, on the gate AN" (line 7). Cited by `rust/gate/crates/checks/src/checks/file_scale.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 19 of `docs/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-19: sorted: "the gate" names no file; the checks it states.

| guard | what it does | escape |
|---|---|---|
| the gate | the PREFLIGHT first (`make preflight`: the derived files, the record, its pointers, `make quick`, the changed engine lines a quick test runs; feature 375), the 100% floor, the 1,000-line bar, the 100-statement function cap (`check-function-cap.py`, first in `static` and `quick` and at the push - feature 370), `ratchet.py` (a target that gets slower fails), `rust/gate/crates/checks/src/checks/documents/agent_models.rs` (the pinned tiers, and `omitClaudeMd` on every agent file but the one the test names) | `FILE_SIZE_OK` in the file, `PREFLIGHT_OK`; no green when the tree moved during the run |

## 2026-12-18: every source file, not Rust alone (496 T28)

Check file-scale read `.rs` files alone, while the `Makefile` stood at 1,892 lines and `tests/hooks/test-sync-with-main.sh` at 1,273 (`wc -l`, 2026-12-18). On 496 T08's ruling on row X-13b (`specs/496-retire-spec-kit/inventory/b-code-and-guards/principle-x.md`) it reads every kind of source file the tree holds: shell, Python, JavaScript, CSS, C, PowerShell and jq files, a script named with no extension by its `#!` line, and Makefiles. No other file stood over the bar. The suite was split: its cases are in `tests/hooks/sync-with-main-cases.land.sh` and `tests/hooks/sync-with-main-cases.sync.sh`. The `Makefile` carries a `FILE_SIZE_OK` reason: its readers take it whole by its one path. The guard table's row said "a Python file" until then.

## 2026-12-19: two rules of the constitution's Principle X written in (496 T09)

Clause 13's shape for a split file and its limit on the escape stood only in the constitution, which feature 496 deletes; the decision called the escape "the clause's own carve-out". Both are now in the decision in full (rows X-13c and X-13e, `specs/496-retire-spec-kit/inventory/b-code-and-guards/principle-x.md`). What the check refuses is unchanged.
