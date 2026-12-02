---
kind: adopted
title: the push's checks on the research record
for: nothing reaches main with a broken heading or pointer, a partial citation, an unattributed ruling of the GM's, a download list rewritten, a record that does not build, an unmarked amount of money or a stale glossary
measured: unmeasured
first-audit: each row's refusals over thirty days, counted from the push's logs, against correct work refused
measurement: none per check: each is a row of the push's table (rust/gate/crates/cohort/src/push.rs), run at every push; how often each refused is not counted apart
command: scripts/gates/l7r-gate.sh check <name> --selftest; the push's table (rust/gate/crates/cohort/src/push.rs)
falsifier: a check that has never refused in ninety days (it buys nothing), or one that refused correct work
threshold: zero refusals in ninety days, or one wrong refusal (GUESS)
cost: each a part of the push's run; the landings' side books the push under `landing` (1.8 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed))
last-audited: never
cadence-days: 60
covers: push check entry-headings selftest
covers: push check entry-headings
covers: push check research-pointers selftest
covers: push check research-pointers
covers: push check partial-citations
covers: push check gm-attributions
covers: push check downloads selftest
covers: push check downloads
covers: push check record
covers: push check money-candidates
covers: push check glossary
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Each row's refusal text names its feature (234, 301, 312 FR-020, 313; gm-attributions is 451 T233, which the plan review named). A selftest row proves its check still fires.
