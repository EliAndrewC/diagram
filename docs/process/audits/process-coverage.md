---
kind: adopted
title: the process reviewer notes' coverage check
for: no note for the process reviewer is added without an id, no item stands without a row, and no row is taken out (479 spec FR-003; 530 T09 took where an item stands out of the ledger)
measured: 2026-12-07
measurement: 0.45 s a run (two warm runs of the launcher and the check over the real tree, 184 rows, 1,344-line notes, by /usr/bin/time; the first run, 35.9 s, built the binary)
command: scripts/gates/l7r-gate.sh check process-coverage .
falsifier: a run past 2 s on the real tree, or a refusal of correct notes or ledger rows
threshold: 2 s a run, or one wrong refusal (GUESS)
cost: each a part of make quick's and the push's run, and of make file-staged where the notes or the ledger change; booked with them
last-audited: never
cadence-days: 60
covers: push check process-coverage
---

479 T03, written 2026-12-07. Plan D5 places the check at the push, in make quick and at make file-staged. The filing matters because
the notes reach main through the session's spec-only filings, which the fast track lays onto develop with no gate of the lane's
(468 T192). A check at the push alone would never see a note added without an id. Since 498 T16 (2026-12-25) such a filing waits for the promotion instead.
