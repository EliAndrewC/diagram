---
kind: adopted
title: the docs/ and dev/ inventory (484 T01) - one page of keep / move / merge / delete with its evidence
for: dev/ dissolves into one docs/ tree nested by kind, every docs/ and dev/ path under a row, read from metadata and capped peeks under a token budget (spec 484 US1)
measured: 2026-12-08
measurement: docs/records/measurements/2026-12-08/484-t01-inventory/record.md and table.md - 2,141 paths at e78b1eefbb, 29 rows, 45 .md over 20,000 bytes, the pass's tokens and the weekly meter before and after
command: docs/records/measurements/2026-12-08/484-t01-inventory/inventory.sh, summary.sh, split.sh, spent.sh (bash, jq, git grep)
falsifier: a docs/ or dev/ path under no row, a move T03 makes that no row names, or a reference to an old path left live after T03
threshold: one path unrowed or one live old reference reopens it
cost: one builder pass, under 2,500,000 tokens; no file read past its peek
last-audited: 2026-12-08
cadence-days: 30
---
# The docs/ and dev/ inventory (484 T01)

The table is `docs/records/measurements/2026-12-08/484-t01-inventory/table.md`; the commands and the budget readings are its `record.md`.
It is the record of what feature 484's moves do and why, handed to the GM with the result (spec 484 US1 scenario 7), not a gate.

The per-file audit (484 T29, the GM 2026-12-08, `specs/484-docs-dev-cleanup/request.md`, "One process folder, and a per-file audit (2026-12-08)") is the same folder's `per-file.tsv`, one keep / delete row for each docs/ path or unit, written by `t29-audit.sh`; its
summary closes `table.md`.
