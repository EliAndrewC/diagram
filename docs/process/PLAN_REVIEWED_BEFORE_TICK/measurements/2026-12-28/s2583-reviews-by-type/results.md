# What each type of task gets in reviews, and what it should get (S2583, 2026-12-28)

The GM asked for reviews that suit each type of task, and no more. This is a proposal for him to rule on; nothing is changed by it.

**The answer.** Three changes would each save up to 9 to 15 M of price a day, and one would spend some 3 M on work that nobody reviews now.
The day's whole spending was 461.9 M (S2536).

| | proposal | saves, M a day | what it gives up | task |
|---|---|---|---|---|
| 1 | A review that refuses only written answers is settled without another round | at most 15 | of 9 later-round blocks read, 1 changed what was built | S2586 |
| 2 | A small fix that changes no process rule is not looked at after it lands | at most 14 | of 115 such looks in 14.75 hours, 3 found an earlier attempt that asks more of the work | S2587 |
| 3 | A large fix or speed-up that changes no rule is reviewed for its design and its gaps alone | 9 (GUESS: half the price) | finds made through the history: 4 of 20 blocks in S2565 | S2588 |
| 4 | An analysis has its main figure made again by another agent | costs 3 (GUESS) | - | S2589 |

They overlap, so the savings do not add up. Proposal 2 and S2561 (judge one change in five) are two answers to the same question: one or the other.

## What each type gets now, and what it should get

"Now" is 2026-12-28 02:15Z to 17:00Z, 14.75 hours, since small changes stopped waiting for a review (S2212). A small change has under 100 code
lines and says so. **Price** is S2536's: tokens weighed by their list price. The looks after landing come in batches, and are shared evenly.

| type and sort | tasks built | building, M | reviews before landing, blocked | M | looks after landing, blocked | M | should get |
|---|---|---|---|---|---|---|---|
| Hook, Lane, Check, Task handling: small fix | 76 | 43.9 | 0 | 0 | 70, 19 | 5.4 | **none** (2) |
| the same: small change of a rule | 28 | 20.5 | 0 | 0 | 27, 7 | 2.0 | the same |
| the same: large fix | 25 | 23.8 | 38, 17 | 9.1 | 1, 0 | 0.1 | **a narrower review** (3), one round where only answers fail (1) |
| the same: large change of a rule | 27 | 37.3 | 43, 24 | 12.3 | 0 | 0 | the same review; one round where only answers fail (1) |
| Review: small, large | 12 | 8.6 | 3, 2 | 0.7 | 10, 2 | 0.8 | as the four above, by size and rule |
| Performance: small | 45 | 45.0 | 4, 3 | 1.1 | 35, 15 | 2.6 | **none**, unless it changes a rule (2) |
| Performance: large | 22 | 41.5 | 33, 22 | 9.0 | 1, 0 | 0.1 | **a narrower review** (3), one round where only answers fail (1) |
| Measurement: a tool | 11 | 17.2 | 20, 11 | 4.8 | 2, 0 | 0.2 | the same, as code; one round where only answers fail (1) |
| Measurement: a plain figure | 13 | 8.5 | 2, 1 | 0.5 | 4, 3 | 0.3 | none where it lands no code, as now |
| Measurement: an analysis | 11 | 8.7 | 2, 1 | 0.4 | 1, 0 | 0.1 | **a different review** (4) |
| Rule text | 18 | 13.4 | 5, 2 | 1.6 | 15, 7 | 1.1 | the same |
| Move | 1 | 0.1 | 0 | 0 | 0 | 0 | the same |
| Map, Research | 0 | 0 | 0 | 0 | 0 | 0 | the same: not judged, see below |

Fourteen more looks, 1.1 M, were at changes with no task of their own. In all: 268.7 M of building, 150 reviews before landing at 39.4 M, and
looks after landing at 13.5 M: 20 of review for each 100 of building. The round arbiter took 2.3 M more.

**Which model** each should run on is S2582's to say. Two parts fit what he described as asking whether certain things were done: whether
answers name the attempts they should, and proposal 4's making a figure again.

## What the reviews changed

80 reviews were read: for each of eight groups of types, 5 blocked and 5 clear, evenly spaced from 12-26 16:00Z to 12-28 17:00Z. The 32 tasks
S2565 drew are left out. `readings.tsv` has a line for each.

| | read | changed what was built, or the figure found | filed a task | words alone |
|---|---|---|---|---|
| blocked, the plan reviewed | 26 | 11 | 2 | 13 |
| blocked, the process rule alone | 14 | 1 | 0 | 13 |
| clear | 40 | 0 | - | - |

- **A plan review is worth having on large work.** It blocks 83 of 150, and 11 of the 26 blocks read changed the work: 42%, 26 to 61% by
  chance. So about one review in four does.
- **What helps is reading the design and looking for gaps.** 7 of those 11 came that way: S1479, S144, S2056, S155, 529 T05, S2287 and S2279. Three
  came of a question's answer (S2042, S1877, S2311), and one of an earlier attempt (S2312).
- **Most blocks are about answers.** Of the 95 blocked plan reviews kept for 12-28, 54 refused nothing but an answer: on the process rule, or on a
  type's question list.
- **The rule judged alone seldom changes the work**: 1 of 14 here (S1177), and S2565 found 4 of 20 for the rule in either kind of review.
- **After landing it is the same.** 180 changes were judged and 56 blocked. 4 of the blocks held an earlier attempt that asks more of the work
  (S2308, S2030, S1175, and a hand fix that S2528 had already put right).
- **By type** 5 blocks each are too few to rank: of 5, the work changed in 2 of Lane, Hook, Check, Performance and Measurement, in 1 of
  Task handling and Rule text, and in none of Review. So the proposals go by size and by whether a rule changes, not by type.

## Maps and research

No map or research task was built in these hours, so there is nothing to price. The review ledger's rows since October hold findings for most
runs of the agents that check sources and quotations, which gives no ground for taking those away. They are to be judged when map work starts again.

## How it was measured, and what it does not hold

    split.py 2026-12-26T00:00:00 2026-12-28T17:00:00 runs.jsonl     # S2536's, in docs/process/TASK_USAGE_LOGGED/measurements/2026-12-28/s2536-tokens/
    verdicts.py runs.jsonl v.jsonl                                  # each review's last words and verdict
    now.py v.jsonl 2026-12-28T02:15:00 2026-12-28T17:00:00          # the table by type, and the looks after landing
    grounds.py 2026-12-28                                           # what blocked reviews refused
    rows.py, draw.py                                                # the longer window, and the reviews read

`tables.txt` holds what they printed.

- **Beside the first count**: `bytype.py` found reviews to be 11 to 24% of a type's building and reviews together over a day; here it is 16% (52.9 of 321.6 M).
- **One reader's judgment**, checked by nobody else, from the first 900 to 1,100 characters of each verdict, the builder's next edits, and its report
  where these did not settle it. A builder works beside its review, so an edit counts only where the verdict asked for it.
- **Savings are the most there could be**, a day being 24/14.75 of these hours. 1: 54 of 95 of the later rounds' 16.0 M, as if later rounds followed all
  blocks alike. 2: the looks at small fixes, Performance and Review whole (8.8 M), some of which do change a rule. 3: half of the first rounds' 11.4 M.
- **The looks are counted by day**, all of 12-28 up to the reading, and their price to 17:00Z.
- **Analysis or plain figure** was told by reading the titles; the list stands in `now.py`.
- **Not seen**: what a clear review let through, and faults a missing review would have let land. The other checks of a landing, which go by what
  changed and not by type (`message-check` 0.3 M, `builder-step-check` 6.2 M), are not in the table.
