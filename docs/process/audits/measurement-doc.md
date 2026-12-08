---
kind: adopted
title: the measurement document's drift check
for: every measurement make target and measure-crate module named in docs/guidance/process/measurement.md, and every other Makefile target recorded as ruled out with its reason, so the document does not drift by forgetting (479 spec FR-034, SC-026; plan D29)
measured: 2026-12-07
measurement: 0.07 to 0.09 s a run (two warm runs of the launcher and the check over the real tree, by /usr/bin/time; the first run, 64.6 s, built the binary); on the tree it named 47 measurement targets (41 by rule 1, 6 by rule 2), 38 modules and 241 ruled-out targets
command: scripts/gates/l7r-gate.sh check measurement-doc .
falsifier: a run past 2 s on the real tree, or a refusal of a target or module the document names, or of a well-formed ruled-out entry
threshold: 2 s a run, or one wrong refusal (GUESS)
cost: one part of make quick's run and the push's; booked with them
last-audited: never
cadence-days: 60
covers: push check measurement-doc
---

479 T33, written 2026-12-07. Plan D29 places the check where the other document checks run, `make quick` and the push's table.
Its known limit is FR-034's, stated in the document's section 8: no check catches a target wrongly recorded as ruled out.
