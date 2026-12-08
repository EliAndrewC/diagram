# REVIEWER_CALIBRATION measured again on its landings trigger (479 T39, 2026-12-07)

The trigger: `make process-owed` printed `REVIEWER_CALIBRATION: 159 task(s) landed on origin/main since 2026-12-07, its trigger
100 - measure it again`. `docs/process/REVIEWER_CALIBRATION/decision.md`'s "Its trigger" asks the measure run again and its line
added to `measurements.jsonl`.

## Commands

- `make reviewer-calibration JSON=1` in the pool tree at `99c23064bb` (develop; its review ledger, `arbiter.jsonl` files and
  `tasks.md` regression marks identical to staging `cffddba6fe`'s, `git diff --stat`; origin/main `7931aed57d` is an ancestor):
  0.69 s wall. Output `calibration.json` here, its line 2 of `docs/process/REVIEWER_CALIBRATION/measurements.jsonl` with `date`,
  `command` and `base` prefixed.
- `make reviewer-calibration` (the table), `calibration.txt` here.
- The per-reviewer change against line 1 (base `5dba8a8b5a`) read with `jq` over the two lines (below).
- `make process-owed` after the trigger's `since` moved to 2026-12-08: `none owed`.

## Figures (counts of ledger rows and arbiter rulings; rates a fraction of runs)

22 reviewers, the same as line 1. None reads too harsh or too lenient at the GUESS lines; four under 20 runs (entry-drift 10,
settlement-review 9, perf-audit 6, fix-check 5), as before. 393 arbiter `ask` rulings unread (384 at line 1); 194 capped-round
accepts silent on `reviewer` (before 479 T29); 0 regression marks; 0 untied, 0 unread.

The first overturn shares (479 T29's field, absent at line 1): 18 accepts say `upheld` or `overturned`, all `upheld` - record-format
0 of 7, source-reader 0 of 4, quote-check 0 of 4, translation-check 0 of 3. HARSH_OVERTURNED (0.25) is crossed by none.

| reviewer | runs | passes | findings | capped rounds | change since line 1 |
|---|---|---|---|---|---|
| spec-fidelity | 2720 | 111 | 2742 | 28 | +51 runs |
| source-reader | 1488 | 134 | 1370 | 27 | +100 runs, +7 rounds |
| impl-drift | 1254 | 45 | 1309 | 0 | +6 runs |
| record-format | 899 | 75 | 840 | 30 | +33 runs, +7 rounds |
| source-applicability | 848 | 51 | 802 | 0 | +59 runs |
| quote-check | 783 | 89 | 709 | 45 | +30 runs, +6 rounds |
| translation-check | 422 | 411 | 11 | 12 | +33 runs, +8 rounds; pass rate 0.974 |
| spec-fidelity-verify | 291 | 130 | 161 | 0 | +8 runs |
| escalation-check | 293 | 1 | 295 | 0 | +5 runs |
| message-check | 170 | 66 | 122 | 0 | +26 runs, passes 121 to 66 (below) |
| intro-check | 117 | 23 | 94 | 0 | +7 runs |
| modal-form | 229 | 28 | 202 | 27 | +1 run |
| the other 10 | - | - | - | - | unchanged |

message-check's pass rate fell from 0.840 to 0.388 (passes 121 to 66) while its runs grew: the records moved, not the
reader. 477 T96 (`1a5371c247`) corrected 89 misread message-check ledger rows from their replies, 87 PASS to FAIL and 2 to PASS.
Today's reader over that commit's parent and over the commit itself (`docs/records/review-ledger.md` and `specs/` taken by `git archive`
into a scratch root, `l7r-gate.sh reviews calibration --root <it> --json`): message-check 163 runs both, passes 136 then 66,
findings 30 then 113. Line 1 read the uncorrected rows; line 2 is the truer figure. It stays `within` (no regression marks, so the lenient line is not met).

translation-check is the one reviewer past LENIENT_PASS (0.974 against 0.9), `within` because no regression mark names a run it
passed; so it read at line 1 too (0.972).

## The trigger's reset

`ident.json`'s trigger counted from `since` 2026-12-07 by each commit's own day (`owed.rs`'s `landed_since`, `%cs >= since`), so
a run on 2026-12-07 with `since` left or set to 2026-12-07 leaves all 159 of the day's landings counted and the trigger owed. It
moved to 2026-12-08: a landing later on 2026-12-07 (after this run at about 20:10 EST) is counted in neither period. Filed as a
lever (the count read from the last line's `base` commit, exact to the landing).
