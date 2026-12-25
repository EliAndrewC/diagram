---
kind: adopted
title: make reviewer-calibration and its GUESS lines (479 T13, REVIEWER_CALIBRATION)
for: whether a reviewer is too harsh or too lenient is a figure, measured the same way for every reviewer, so its adversarialness can be tuned on evidence (spec FR-028; the GM 2026-12-07, RN-100)
measured: 2026-12-07
measurement: the first run at base 5dba8a8b5a (docs/process/REVIEWER_CALIBRATION/measurements.jsonl line 1): 22 reviewers read from the review ledger's measured table and the round arbiter's capped-round rulings, counted by ruling; none read as too harsh or too lenient at the lines, four under 20 runs. A first reading counted every capped-round accept as an overturn and read modal-depiction (47 of 48), modal-research (23 of 25) and modal-form (27 of 27) as too harsh; 8 of those accepts read in full showed 7 upholding their reviewer and 1 overturning it in prose alone, so no accept is counted as an overturn (calibration/upheld.jsonl pins two) unless its ruling says so: since 479 T29 a round's accept names `reviewer` `upheld` or `overturned`, and HARSH_OVERTURNED reads the share of the rulings that carry it, none yet. The command runs in about a second over the ledger's ~11,000 lines. The lines themselves are GUESSes, no measurement behind them yet. Line 2, measured again on the landings trigger (479 T39, record docs/process/REVIEWER_CALIBRATION/measurements/2026-12-07/479-t39-reviewer-calibration/record.md, base 99c23064bb): 22 reviewers, none too harsh or too lenient; the first overturn shares, 0 of 18 accepts that say; message-check 0.840 to 0.388 pass rate from 477 T96's 89 corrected ledger rows, not the reader
command: make reviewer-calibration (JSON=1 for the recorded line)
falsifier: a reviewer the lines read as too harsh whose wording-only fixes, read by hand, changed what the work says (the reader wrong), or a regression mark later tied to a reviewer the lines read as within; either moves the line it shows wrong
threshold: two such misreadings in one landings period of 100 tasks (GUESS)
cost: none on any path: run by hand and when its landings trigger is owed; make task-time books it under the make target's own row
last-audited: never
cadence-days: 30
covers: MIN_RUNS
covers: HARSH_WORDING
covers: HARSH_OVERTURNED
covers: LENIENT_PASS
covers: LENIENT_REGRESSIONS
---
The command is the measure plan D22 asks for: one ident, `REVIEWER_CALIBRATION`, records every reviewer's calibration, and its
readers are named in `rust/gate/crates/review_ledger/src/reviews/calibration.rs`'s module doc. The five constants are the lines a
reading is taken against, each a GUESS (FR-028) carried in `docs/process/REVIEWER_CALIBRATION/ident.json`'s values, which
`check process-idents` holds to the code. Nothing acts on a reading yet (the ident's enforcement is `none`), so a wrong line costs
a misreading, not a mistuned reviewer; the self-assessment checklist's items 3 and 4 are where a misreading is looked for.
