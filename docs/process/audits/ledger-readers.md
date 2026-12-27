---
kind: adopted
title: the push refuses a source that reads the review ledger and is not listed
for: an eject keeps the review ledger's rows, which does no harm while no reader takes a row for a task's state; a new reader is looked at once, by the change that adds it
measured: unmeasured
first-audit: each refusal over ninety days, read for whether the reader refused took a row for a task's state
measurement: none kept: its runs are in the usage log as check-ledger-readers
command: scripts/gates/l7r-gate.sh check ledger-readers; the list is rust/gate/crates/checks/ledger-readers.jsonl
falsifier: every refusal was a harmless reader that only owed its line, so the list has bought nothing
threshold: no reader refused for what it read in ninety days (GUESS)
cost: one git diff and a read of the changed Rust files at a push, not timed apart
last-audited: never
cadence-days: 90
covers: push check ledger-readers
---
It took the place of a unit test of `land_carry` that walked every source under `rust/` (461 T136), which turned promotions red for a new
reader that was no fault (check-3124, check-3579; 501 T36).
