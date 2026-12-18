---
kind: adopted
title: the check bundles' size caps
for: an agent's bundle holds what its check needs and fits the Read tool and the agent's context, so a check reads one bundle instead of the repository
measured: unmeasured
first-audit: the review ledger's CANNOT-TELL rows over thirty days, each traced to whether a cap cut its bundle
measurement: measured in part: NOTES_BUDGET 12,000 bytes (the median notes file 4,838, p90 8,599, 2026-09-29); PART_CHARS 50,000 (the Read tool returns about 60,000, feature 312, 2026-10-02); INDEX_CAP 420 (FR-009's sentence whole at 418; 267 of 4,686 lines marked at 420, 2026-11-20); GUESS or the plan's: BUNDLE_CHARS 150,000, BUNDLE_TOKENS 60,000, PART_TOKENS 20,000, CALLEES_MAX 6, CHASE_CHARS 30,000 (D47b), TRIAGE_SKIP_MAX 3 (430 D6), CANON_CAP 15, WORDS_CAP 40,000
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a check's verdict CANNOT-TELL because its bundle cut what it needed, or a bundle read in part
threshold: one CANNOT-TELL a week traced to a cap, in the review ledger (GUESS)
cost: a bundle's tokens are its agent's input: plan review agents 1,696.2 min, claims round agents 0.6 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 30
covers: BUNDLE_CHARS
covers: BUNDLE_TOKENS
covers: PART_CHARS
covers: PART_TOKENS
covers: CALLEES_MAX
covers: CHASE_CHARS
covers: TRIAGE_SKIP_MAX
covers: NOTES_BUDGET
covers: INDEX_CAP
covers: CANON_CAP
covers: WORDS_CAP
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/gate/crates/uncited/src/bundles.rs, claims/src/claims/{context,commands}.rs, bundle/src/record/bundle/check.rs, plan/src/plan/bundle.rs, record/src/record.rs, measure_session/src/measure/stepback_bundle/words.rs.
