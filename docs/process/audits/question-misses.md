---
kind: adopted
title: each correction the GM makes is answered with the question of our lists that should have caught it
for: question lists that learn from what the GM had to catch himself
measured: 2026-12-25
measurement: before - no correction named a question; a trial over 187 of his turns held 43, 40 rightly
command: make question-misses
falsifier: rows opened where his words correct nothing, rows the helper leaves, or questions sent back and reworded that miss again
threshold: over 5 of the first 20 rows answered NONE=, or any row filed by its two days (each a GUESS)
cost: a background read of about 6 s at each message of the GM's, some 125 a day at $0.011, and one of 3.7 s at most, about $0.02, at each miss; one Opus helper a day (S1791), not yet timed, and one line to the session
last-audited: 2026-12-25
cadence-days: 14
covers: .claude/agents/question-miss.md
---

`GM_ESCALATIONS_FILTERED.correction_names_question` (S1784, S1791). The figures are the trial's,
`docs/process/GM_ESCALATIONS_FILTERED/measurements/results/2026-12-26T00-50-00Z/results.md`.

At each look, by `make question-misses`: the share answered `NONE=`, the rows whose task the two days filed, and whether a question that was reworded has missed again since. What
each shortfall changes:

- Too many `NONE=`: put their words to the prompt, `miss/corrected.txt`, and measure it again. If that does not help, take the rule out.
- A row filed by its two days: the helper failed or left it. Its output is under the lane's `agents/question-miss-*.log`, and the page says why.
- A reworded question that misses again: the wording is not the fault. Ask whether the lists are answered with care at all.
