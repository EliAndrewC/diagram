---
kind: adopted
title: the session's filing refuses on a check pass with no ledger row only once the pass is a day old
for: every check pass gets its row in the review ledger, and a session still at work is not stopped for passes it writes the rows of at its end (CHECK_PASS_OWES_LEDGER_ROW.push_refuses)
measured: unmeasured
first-audit: the filings refused, the uses of LEDGER_ROWS_OK at a filing, and the passes older than a day still with no row, over the span of the last 100 landed tasks
measurement: none of the day itself, a GUESS. What asked for the refusal: 111 passes tied to no open task, dated 2026-12-12 to 2026-12-21, had no row and nothing had named them (docs/process/CHECK_PASS_OWES_LEDGER_ROW/history.md, 2026-12-23)
command: the newest measure.sh under docs/process/CHECK_PASS_OWES_LEDGER_ROW/measurements/results/; make guard-log for the uses of LEDGER_ROWS_OK
falsifier: the escape taken at filings as routine, or a row written twice because the pass's own session was still to write it (the wait too short)
threshold: LEDGER_ROWS_OK used at a filing more than 2 times over the span of the last 100 landed tasks (2%, a GUESS; the decision's own), or one row written twice
cost: one reading of the ledger's owed passes at each `make file-staged MSG=` in the coordinator's tree; a refusal costs the session the writing of the rows
last-audited: never
cadence-days: 30
covers: FILING_WAIT_DAYS
---

`FILING_WAIT_DAYS` = 1 (`rust/gate/crates/land_filing/src/file_staged/own_passes.rs`, 502 T71). Weighed there and declined: every pass at
the filing, the day's own too, since most are of sessions still running.
