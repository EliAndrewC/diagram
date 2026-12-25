# 499 T63: the parts of a task left unsaid, counted again with the NOT BUILT field

Measured 2026-12-25 over 40 code tasks drawn at random from the 504 that reached `develop` between 2026-12-21 03:19Z, when the
`NOT BUILT` field landed (494 T42), and 2026-12-25 13:00Z. The count before it is 489 T92's
(`docs/records/measurements/2026-12-18/489-t92-left-undone/results.md`).

## The short answer

- **2 of 40 tasks left a part out without saying so** in the report or the commit body, against 5 of 40 before the field.
- **No gate at the hand-in.** All 40 reports hold the field. Both silent parts are in reports that wrote something in it, or `none`, in
  good faith: a gate could check that the field is there, not that it is complete.
- **The fall is likely but not proved.** By parts it is 2 of 115 against 8 of 112; by tasks, chance alone would give a gap this wide about
  one time in five.

| | before the field | with it |
|---|---|---|
| tasks with a silent part | 5 of 40, 12.5% (95% 5.5 to 26.1) | 2 of 40, 5.0% (95% 1.4 to 16.5) |
| silent parts | 8 of 112, 7.1% (95% 3.7 to 13.5) | 2 of 115, 1.7% (95% 0.5 to 6.1) |
| of them explained in the plan section or a test file | 7 | 1 |
| of them said nowhere | 1 | 1 |
| parts not built, said or not | 23 of 112 | 15 of 115 |

One-sided Fisher exact tests: 0.22 by tasks, 0.046 by parts. Parts of one task are not independent, so the second flatters.

## The two parts

| task | part | where it was said | what it cost |
|---|---|---|---|
| 501 T15 | weigh whether this slip earns an earlier check, and say so | the plan section, which weighed it and refused it | nothing found |
| 501 T91 | merge the finished commit onto a `staging` that moved, whatever moved, with the generated files out of the way | nowhere: the report gives the rule as built, for moves in `specs/` alone | the hand-ins' line was taken up again the next day by 516 T01 |

501 T91's line is one of the longest in the sample, and its report names two other parts it did not build. The missed one stands at
the line's end, after a "weighed first". 516 T01 cites T91's turns and about 55 hours of summed waits. That naming the part would have
brought 516 T01 sooner is not shown.

## What the field holds

Of the 13 parts not built and said so, 10 are in the field. The other 3 are elsewhere in the report, under a field that says `none`: 502 T02's
render time and 522 T62's figures under MEASURED, and a part of 497 T04 another task had built, under BUILT. The session reading the
whole report learns of them; one reading the field alone does not.

## Why no gate

- A gate on the field's presence would have refused none of the 40.
- A gate asking each clause to be marked would cost every hand-in a list, to catch 1 task in 20, and would not catch a builder who
  splits the line and overlooks the same clause.
- **What reopens it**: a silent part that costs a duplicate task or a defect, or a later count of 40 with 5 or more tasks silent, the rate
  before the field.

## How it was measured

`commands.txt` holds the commands and `sample.json` the 40; `rulings.tsv` has a row a part and `tables.txt` the tally, made by 489 T92's own
`tally.py`. Each line was split into what it asks for and each part ruled from the line, the commit body and the report; where
those did not settle one, from the diff, its tests or the plan section.

Two things differ from the first count:

- **The population.** Validation has been off since 2026-12-22, so the lane's log lists few landed batches: 12 code tasks. The landed commits
  are `develop`'s own instead.
- **What is left out.** Of 833 tasks, 309 of a docs kind (mostly conversions whose code changes are comments) and 20 with no report file.
  The first count left out neither; its 424 held 16 docs tasks and none was drawn.

## Limits

- One reader split and ruled the parts, not the reader of the first count. Another split moves the rate by parts more than by tasks.
- The rulings lean on what the reports say was built. The code was opened only where a report left a doubt, so a part wrongly
  reported as built is not found here.
- The sample holds more test-speed tasks, whose lines split into few parts and are mostly built.
- A builder briefed just before the field landed may have read the old format; all 40 reports have the field all the same.
