---
kind: adopted
title: the push's checks on the process
for: nothing reaches main with stale make docs, a review pass with no ledger row, a spec-lint finding, an open feature with no Affects line, a conflict marker, an ungated tree or a feature closed short
measured: unmeasured
first-audit: each row's refusals over thirty days, counted from the push's logs, against correct work refused
measurement: none per check: each is a row of the push's table, run at every push; sync-with-main's closing-owes refused 660 times (make audit, 2026-12-02) and is the closing row's
command: scripts/gates/l7r-gate.sh check <name> --selftest; the push's table (rust/gate/crates/cohort/src/push.rs)
falsifier: a check that has never refused in ninety days, or one that refused correct work
threshold: zero refusals in ninety days, or one wrong refusal (GUESS)
cost: each a part of the push's run, booked under `landing` in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 60
covers: push check make-docs
covers: push check ledger-owed
covers: push check spec-lint selftest
covers: push check spec-lint
covers: push check open-features check
covers: push check conflict selftest
covers: push check conflict
covers: push check gate-stamp selftest
covers: push check gate-stamp
covers: push check closing
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. gate-stamp is the green-gate guard: a push without a green make done stamp for its tree is refused. closing is feature 375's. The row gm-questions (feature 432) went with S1530: the questions are kept outside git, so no push carries one.
