---
kind: declined
title: a builder's checks testing every crate that declares it reads a document or a setting the work changed
for: S1577, "mend it there for every such file and not for these two alone"
measured: 2026-12-26
measurement: 1,288 task commits of 2026-12-23 to 2026-12-26 replayed against the crates' declared reads, 253 of them owing 703 crate runs more, the one tried 121 s at a load of 60; 1,909 promotion logs since 2026-12-12, one test of a document red in three separate faults, all three of changes that compile nothing by rule (docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-26/standalone-s1577-document-readers/results.md)
command: python3 -I docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-26/standalone-s1577-document-readers/tally.py
falsifier: what would reopen it - promotions red on tests of a document the work changed, in work that changed Rust code, so that the wider choice would have caught them
threshold: 3 such faults in 30 days (GUESS)
cost: none: measured, not built
last-audited: 2026-12-26
cadence-days: 30
---

The test choice knows which crate reads which file already, and promotion uses it. Only the builder's run does not, and that is left so:
it would cost builders hours a day and would have caught none of the faults that came back.

The one that does come back, the three modal checks' agent files left behind their guidelines, is S1777's: the promotion runner writes them
again. Having `make builder-checks` write them was built here too and taken out, since that waits on the GM's word (S1747, in
`docs/process/CHECK_RUN_AT_LATEST_STAGE/history.md`).
