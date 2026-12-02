---
kind: adopted
title: the 1,000-line bar and the directory ceiling
for: no file past about 1,000 lines and no directory past 5,000 files, unless the file argues its carve-out in itself
measured: 2026-12-02
measurement: make audit on 2026-12-02: every one of 1,996 Python files at or under 1,000 lines; five directories near the ceiling (glossary 2,889 files, works-cited 2,696, questions 1,705); MAX_LINES 1,000 is constitution X clause 13 (gated since feature 173); MAX_DIR_FILES 5,000 and MIN_REASON 40 (a FILE_SIZE_OK reason's characters) carry no measurement
command: make audit (its Files past the bar section); scripts/gates/l7r-gate.sh check file-scale .
falsifier: a split forced by the bar that made the code harder to read (a reviewer's finding), or a FILE_SIZE_OK carve-out taken as routine
threshold: more than 3 carve-outs open at once, or one split judged harmful in thirty days (GUESS)
cost: a fraction of a second in make quick and the push (make quick 2 runs, 0.8 min, in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed))
last-audited: never
cadence-days: 30
covers: MAX_LINES
covers: MAX_DIR_FILES
covers: MIN_REASON
covers: push check file-scale
covers: push check file-scale selftest
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. rust/gate/crates/checks/src/checks/file_scale.rs. The bar is the constitution's; this entry audits its cost, not the rule.
