---
kind: adopted
title: the process idents' check
for: every process ident's directory whole and its ident.json well formed, both declarations present (enforcement and self-assessment), and no PROCESS citation or COVERED row naming an ident with no directory (479 spec FR-007 to FR-012, FR-018, FR-019)
measured: 2026-12-07
measurement: 0.24 to 0.27 s a run (two warm runs of the launcher and the check over the real tree, no ident directory and no citation yet, by /usr/bin/time; --owed 0.40 s; the first run, 153 s, built the binary)
command: scripts/gates/l7r-gate.sh check process-idents .
falsifier: a run past 2 s on the real tree, or a refusal of a well-formed ident or citation
threshold: 2 s a run, or one wrong refusal (GUESS)
cost: one part of make quick's run and the push's; booked with them
last-audited: never
cadence-days: 60
covers: push check process-idents
---

479 T05, written 2026-12-07. Plan job 2 of T05 places the check in make quick and the push's table. `make process-owed` is its
`--owed` form. That form runs each figure trigger's make target, so its cost is that target's and is never paid at the push.
