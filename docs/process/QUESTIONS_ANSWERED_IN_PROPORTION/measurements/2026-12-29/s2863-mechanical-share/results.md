# How much of feature 532 was mechanical (S2863, 2026-12-29)

Question: which of 532's tasks would have been marked mechanical, and what share of its spend were they?

**Answer.** 8 of the 71 tasks with a line in the usage log, 12.8% of the price. Another 14, 24.3%, were part moving and part deciding: they would be
marked only for the half that moves, had they been filed as two. The other 49, 62.9%, settle, build, mend or measure something.

| | tasks | tokens, millions | price, dollars | share of price | its builders | the same tokens at Sonnet's price |
|---|---|---|---|---|---|---|
| mechanical | 8 | 92 | 42.7 | 12.8% | 36.9 | 18.7 |
| part moving, part deciding | 14 | 170 | 81.3 | 24.3% | 70.0 | 35.0 |
| the rest | 49 | 386 | 210.1 | 62.9% | 189.2 | 95.9 |
| all | 71 | 647 | 334.2 | 100% | 296.1 | 149.6 |

So the mark would have saved about 18 dollars of 334, 5%, if Sonnet took the same tokens. Were every mixed task split and the whole of it moved, which is
the most it could be, 53 dollars, 16%. Builders are 89% of the price, as the task's line has it.

**Three of the eight met a choice that their titles did not show**, each found by the plan review (their reports in `l7r-reports/`):

- T67: `switches idle` had to stay in the gate, or a `make done` run by hand would have been granted no push.
- T77: 11 trees with an older list would have lost 12 guards at the landing.
- T81: edits of three files that guards judge by would have asked no reason any more.

In each the move changed what starts, refuses or reads the thing moved. T19, T66, T68, T82 and S2834 report no such choice.

## Method

- The population: F532.T09 to T99 and S2833 to S2844, as the task names them; an id with no task, or a task still open, is left out.
  T29, T46, T47 and S2838 have no line with tokens in the log and are in no figure.
- `marks.tsv`: one reader's sorting, by each task's title alone, since that is what is known as it is filed; the reports were read only
  afterwards, for the eight. A task is mechanical where the title names what goes where and an earlier task had done the same kind.
- `share.py`, its answer in `output.txt`: a task's last whole line, with what came after its hand-in, all builders and reviews. Prices as
  `rust/gate/crates/measure_usage/src/measure/usage_log/report.rs` has them, every cache write taken at the 5-minute price.

## What it does not show

- What Sonnet would have cost: it may take more turns, or stop. S2864 reads that on live tasks.
- Four of the 71 ran on Sonnet already, T82 of the eight among them; the last column prices their tokens as they were.
- A second reader's sorting. Some of the mixed could go either way.
