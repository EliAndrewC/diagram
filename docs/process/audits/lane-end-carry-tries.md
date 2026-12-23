---
kind: adopted
title: a lost swap of staging carried onto its new tip at most three times by make lane-end's fix-up carry
for: make lane-end carries an ended batch's fix-up commit onto staging as a hand-in (464 T69 (4)), and a writer in a loop cannot hold the lane's end forever
measured: unmeasured
first-audit: the count of lane-end carries that lost a swap, and how many times each, from the carry's Phase lines once 464 T69 has landed
measurement: none yet - no lane-end carry has run since 464 T69
command: jq -c 'select(.src=="lane-end" or .step=="carry")' "$(git rev-parse --git-common-dir)"/l7r-events/*.jsonl
falsifier: a lane-end carry that stopped after its tries while hand-ins were landing normally
threshold: 1 such stop (GUESS)
cost: one no-commit apply and one commit a carry, in the lane's own tree
last-audited: never
cadence-days: 30
covers: TRIES
---
`make lane-end` (`rust/gate/crates/lane_batch/src/fixup_carry.rs`, 464 T69 (4)) carries the ended batch's fix-up commit onto `staging`
as a hand-in, moving `staging` by git's compare-and-swap; a swap is lost only when another writer moved `staging` in the span of
one commit, and the commit is then carried onto the tip that stands and tried again. `TRIES` = 3 is a GUESS: no record states a
number, and it is `HAND_IN_TRIES`' first reading (`hand-in-tries.md`), the same swap in the same span. Weighed: no bound (a writer in a
loop would hold the lane's end forever); one try (a single concurrent hand-in would fail the carry). Written by the session
2026-11-30 after 464 T142's builder found lane-42's push-checks refusing on this constant uncovered (464 T146 files the row that
named no file).
