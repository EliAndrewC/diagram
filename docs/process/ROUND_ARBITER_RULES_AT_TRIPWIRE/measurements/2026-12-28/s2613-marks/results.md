# Which of the arbiter's rulings a script could give from the bundle's marks (S2613)

**Figures.** measured 2026-12-28 (the harness's `round-arbiter` transcripts and the ruling files; commands below).

**Counted.** Every `round-arbiter` agent run with a transcript, 420, from 2026-12-17T19:18Z to 2026-12-28T18:25Z, each beside
the marks and round verdicts its own bundle showed it and the ruling recorded for it. Price is M of price (a fresh token of
claude-opus-5-5 weighs 1, the other kinds by list price). Median run 69 s and 0.07 M, the largest 0.66 M; whether the work
waits on a run was not measured. Not counted: runs before 2026-12-17, the price of the session that dispatched, and whether
a ruling was right.

**Commands**, from a checkout's root:

    bash ../s2251-stated-facts/rulings.sh 2026-09-01 > rulings.jsonl
    python3 -I marks.py rulings.jsonl rows.jsonl     # reads ~/.claude/projects, which is swept; rows.jsonl is the saved run
    python3 -I tally.py rows.jsonl                   # the figures below

## By trigger

| runs on | runs | price M | accept | continue | process-fault | none recorded |
|---|---|---|---|---|---|---|
| a process question (`ask:`) | 175 | 15.9 | 110 | 62 | 3 | 0 |
| one round cap | 194 | 16.6 | 142 | 23 | 1 | 28 |
| a batch of caps | 50 | 12.8 | 37 | 12 | 0 | 1 |
| a reversal | 1 | 0.1 | 1 | 0 | 0 | 0 |
| all | 420 | 45.4 | 290 | 97 | 4 | 29 |

No red-gate, cascade or hour run in the period.

## The marks

A bundle carries NEW, REPEATED and REVERSING marks only for rounds of the record's checks: 109 runs, 22.0 M. The other 311 runs,
23.4 M, carry none: a question is free text, and a spec-fidelity round shows its verdict alone.

The script tried: a reversal or oscillation is `process-fault`; a clean or all-REPEATED last round is `accept`; a NEW finding in the
last round is `continue`. It agrees with **28 of the 80** ruled marked runs; "always accept" agrees with 53.

| last round shows | runs | price M | ruled accept | ruled continue | none recorded |
|---|---|---|---|---|---|
| a reversal or oscillation | 3 | 0.5 | 2 | 0 | 1 |
| clean | 1 | 0.1 | 1 | 0 | 0 |
| all REPEATED | 2 | 0.3 | 2 | 0 | 0 |
| a NEW finding | 100 | 20.6 | 47 | 25 | 28 |
| findings, no mark | 3 | 0.5 | 1 | 2 | 0 |

- A NEW finding does not say `continue`: 47 of 72 such rulings were `accept`. The mark is word overlap (`marks.rs`, `repeats`),
  not whether a finding is material or a first reading, which is what the rulings turn on (`q:0440@3`: eight first reads of
  different sources, accept).
- Some NEW marks are no finding: `translation-check` on `q:0372`, round 2, verdict FAITHFUL, shows 3 NEW marks that are all
  statements that pairs passed. Filed as S2623.
- The clean and all-REPEATED classes are the safe ones for a script, 3 runs and 0.4 M in 11 days: too few to judge or to build for.

## Spec-fidelity rounds at the cap, by the last round's verdict

143 runs, 8.7 M (142 of them plan sections): accept 128, continue 14, process-fault 1.

| last verdict in the bundle | runs | price M | accept | continue | process-fault |
|---|---|---|---|---|---|
| CLEAR (the round is owed by a later edit) | 42 | 3.5 | 39 | 2 | 1 |
| BLOCKED | 100 | 5.0 | 88 | 12 | 0 |
| none read | 1 | 0.2 | 1 | 0 | 0 |

A script that accepts after CLEAR would agree with 39 of 42. It is not filed: 136 of the 142 plan runs were at round 3, which
S132 (2026-12-28, `PLAN_ROUND_CAP` 4) no longer sends to the arbiter; one run at round 4 or later had a CLEAR last round.

## What a ruling gives beside the word

The `why`, the `what` (what is left, to be filed) and, in 14 runs (2.8 M), a `tooling_fix`: 5 of them under `accept`, 5 under
`continue`, 4 under `process-fault`. A script gives none of these.

## Runs that recorded nothing

29 runs, 4.9 M; 27 of them (4.6 M) were refused under FR-017, the single ruling asked while other triggers were owed. All 27 fell
from 2026-12-22 to 2026-12-24, none after: 516 T67 (2026-12-24) narrowed the batch rule. Nothing filed.

## Decided

No script is built for any part of the arbiter. Look again if plan-section runs at round 5 or later with a CLEAR last round pass
10 in a week, or once marks carry whether a finding is material.
