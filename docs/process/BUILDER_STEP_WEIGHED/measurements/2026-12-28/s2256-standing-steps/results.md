# The builders' standing steps, judged for the first time (S2256, 2026-12-28)

Question: could promotion or validation do each step of a builder once for all?

**Answer.** Of the 58 rows never judged, 31 are kept and 27 refused. One refused step had gone already; seven tasks take up the other 26.

| refused | why | task |
|---|---|---|
| `builder-checks`: comments, format, spec-lint, comment-form | validation asks or can ask each; few reds, 132 minutes in two days | S2274 |
| `builder-done`: part sweep, part scratch, direct | nothing left to catch, or done again in the same run | S2275 |
| `builder-done`: ask wording, completes, review_again, decisions | asked again moments later, or stopped finished work, or silent | S2276 |
| `make guard-messages` | validation judges every wording; 653 minutes in two days | S2277 |
| `make wait-reply` | builders wait where they were told to go on; 790 minutes in two days | S2278 |
| nine pages, `make switches`, `make hooks-test`, `make builder-next` | passages or commands their reader does not need; the pages themselves stay | S2279 |
| `brief` | the block stays; the rule file it points to is read where nothing changed, or asks what `make decide` refuses | S2289 |
| `builder-done`: waits and builds | gone since 516 T01, on the GM's words; its row now says `out` | none |

Kept though dear: `process-idents`, 313 minutes a day against the 40 its row states, since 270 tasks in two days had a fault in it that
its own writer mends best; `make decide`, since the review it feeds steers work still being built.

## Method

- `reds.py <day> ...`, run for 2026-12-26 and 27: each step's minutes, runs, red runs and tasks with a red, from the event log's `Phase` lines
  (`reds.txt`). `cost-<day>.txt`: `make builder-steps-cost DAY=<day>`.
- Six `builder-step-check` readings, eight to fourteen steps each, given those files and told to look in the code where a row was silent. What
  each said of each step: `verdicts-checks.md`, `verdicts-hand-in.md`, `verdicts-pages-and-commands.md`. The programs the readers wrote for their own counts: `reader/`.
- The brief's row was judged twice: kept by the first reading, then given `points_to` by S1913 as this work waited to land, and refused by a
  seventh reading of the row so changed. The second verdict stands.

## What it does not show

- One reading a step but for the brief, whose two readings were of different answers.
- Minutes hold a stretch of 2026-12-27, about 19:40Z to 20:27Z, in which the machine slept, and overlapping steps count twice.
- The readers' counts from transcripts sort calls by patterns in their text, so they are approximate.
