---
kind: declined
title: one short page for the builder of a small change in place of the builder rule files
for: S1840, "a builder of a small change starts from one short page in place of the rule files", with the commands' refusals holding the rest
measured: 2026-12-25
measurement: 41 builders of hand-ins under ten code lines (specs/open/standalone-tasks/measurements/2026-12-25/s1840-builder-rules-reading/results.md) - the turns that read a rule file took 9 s of the 228 s to the end of the first edit, medians; one turn took 14 s; the rules were 7.5% of the input tokens up to the hand-in
command: python3 specs/open/standalone-tasks/measurements/2026-12-25/s1840-builder-rules-reading/first.py, after hand_ins.py of s1831-small-change beside it
falsifier: what would reopen it - the turns that read the rules taking a real part of a small change, or their tokens weighing on it
threshold: 30 s at the median, or 15% of the input tokens (GUESS)
cost: none: not built
last-audited: 2026-12-25
cadence-days: 30
---

The task was filed on two medians that stood side by side, 30,786 characters of rules read and 2.8 minutes to the first edit, with nothing
to say that one caused the other. It does not: a builder reads the files in a turn or two and the time goes to the task's papers, the
code and the first runs. A page of no length would save about 9 s a change, against the 2 minutes guessed.

The page would cost more than that. Each rule it left out would be met as a refusal, a turn of 14 s, where a guard holds the rule at all.
And nobody knows that a change is small until its place has been read, so the page would need a second step for the builders whose change grew.

What the rules make a builder do, its answers and its labeled figures, is a cost of its own, and S1839's. The refused read of
`common-end.md`, which costs a second command, is S1506's.
