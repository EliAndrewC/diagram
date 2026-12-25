---
kind: declined
title: a brevity wave over every hook message - the words are the small part of what the hooks cost
for: the GM's ask of 2026-12-17 that the hooks print less, aimed where the tokens go
measured: 2026-12-25
measurement: docs/records/measurements/2026-12-25/494-t15-hook-output-cost/results.md - over the transcripts of 2026-12-15 to 2026-12-24, in weighted tokens a day (a cache read 0.1, a cache write 1.25, output 5), all usage 456.5M, the turns that refusals and Stop blocks force 11.2M, the messages' words 3.3M; rewrites of the fifteen costliest save 0.2M
command: python3 docs/records/measurements/2026-12-25/494-t15-hook-output-cost/rank.py <from> <until> 60 (after its extract.py)
falsifier: the hook messages' words grown to a share of all usage that a wave over every message would pay for
threshold: the words past 2% of all weighted usage over ten days (a GUESS: 0.7% on 2026-12-25)
cost: none: the wave over every message is not run
last-audited: 2026-12-25
cadence-days: 30
---

<!-- PROCESS: GUARD_MESSAGE_TERSE.budget_by_kind -->
Declined: a message-check wave over every hook message (494 T15). Of the 503 messages still firing outside the fifteen costliest, 67 cost
enough to pay back a review. Filed instead: quieter low-yield notices (S139), refusals that need not fire (S141), the fifteen rewrites (S137),
and message-check's brevity rule tightened before a wave over those 67 (S140). S143 makes the measurement one command.
