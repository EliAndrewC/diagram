# REVIEWER_CALIBRATION: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 479 T13 (spec FR-028, SC-021; plan D22), from the GM's words of 2026-12-07 (RN-100), with `make
reviewer-calibration` to measure it. Its first measurement (base `7c4195259f`, its line replaced by the corrected run below): 22 reviewers read
from the measured table and the arbiter's round rulings; three read as too harsh at the GUESS lines (`modal-depiction` 47 of 48
capped rounds overturned over 471 runs, `modal-research` 23 of 25 over 241, `modal-form` 27 of 27 over 228; withdrawn below), none as too lenient
(no `[regresses: <ref>]` mark yet stands in any task line), four under the 20 runs read. The label went from `UNMEASURED` to
`MEASURED` with it. Every line a GUESS; one `landings` trigger, 100 (a GUESS); enforcement `none` (no threshold acted on);
self-assessment the checklist `self-assessment.md`.

## 2026-12-07, before landing: the overturn reader withdrawn

The first reading counted every capped round's `accept` as the arbiter overturning the reviewer, and read `modal-depiction`,
`modal-research` and `modal-form` as too harsh on it. Eight of those accepts read in full (479 T13's closing half): seven upheld
their reviewer - its last round clean, or its findings applied or filed - and one (garden-pond's `modal-form`, an applied edit
undone) overturned it, said only in the ruling's prose. No field of a ruling tells the two apart, so the command now counts each
reviewer's capped rounds by ruling and never as overturns, prints the overturn under what the records cannot give, and reads too
harsh from the wording-only fixes alone; `HARSH_OVERTURNED` (0.05, a GUESS) was removed with it. `measurements.jsonl` line 1 holds
the corrected run (base `5dba8a8b5a`): 22 reviewers, none read as too harsh or too lenient, four under 20 runs.

## 2026-12-07, 479 T29: the overturn read from the ruling's own field

The round arbiter's ruling form gained `reviewer` (`upheld` or `overturned`), which `make arbiter-ruled` asks of every capped
round's `accept` (a batch's value given to each trigger but an exception with its own), so an overturn is no longer said only in
prose. The command now counts each reviewer's rulings that say `upheld` or `overturned`, prints `<overturned> of <both>` for it, and
reads too harsh past `HARSH_OVERTURNED` (0.25 of those rulings, a GUESS) beside the wording-only line. Every accept recorded before
it is counted silent - in no share - and their number printed under what the records cannot give; none was rewritten.

## 2026-12-07, 479 T39: measured again on its landings trigger

159 tasks had landed on origin/main since 2026-12-07 against the trigger's 100, so the command ran again (`measurements.jsonl` line
2, base `99c23064bb`; record `docs/process/REVIEWER_CALIBRATION/measurements/2026-12-07/479-t39-reviewer-calibration/record.md`). No reading moved: 22 reviewers,
none too harsh or too lenient, four under 20 runs. The first overturn shares read 0 of 18 accepts that say. message-check's pass
rate fell from 0.840 to 0.388, from 477 T96's correction of 89 misread ledger rows. The trigger's `since` moved to 2026-12-08: it
counts each landing commit's day, so a `since` of the day measured would leave that day's landings owed.

## 2026-12-07, 479 T40: its landings counted from the last measurement's base

The landings trigger now counts the tasks landed on origin/main after its last `measurements.jsonl` line's base (`99c23064bb`),
not by day from its `since`, so the trigger's `since` is back to 2026-12-07, the day measured: the landings later on 2026-12-07,
which the move to 2026-12-08 left in neither period, now count toward the next measurement.
