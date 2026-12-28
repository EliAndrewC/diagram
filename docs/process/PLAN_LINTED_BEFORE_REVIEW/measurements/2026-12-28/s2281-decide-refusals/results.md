# What `make decide` refuses, and what it kept for the next run (S2281, 2026-12-28)

Question: does a refusal for unlabeled figures alone earn its rerun, and does one refusal say all it could?

**Answer.** The first hardly happens any more; the second did not hold, and is mended.

| | 2026-12-26 to 18:46Z, before S2002 | from then to 2026-12-28T15:05Z |
|---|---|---|
| runs, builders | 824 in 226 | 1,738 in 435 |
| refused | 281 | 595 |
| for labels alone | 84 | 3 |
| a label among other findings | 203 | 37 |

- **Labels.** S2002's one line for a section, told by `make plan-section` before it is written, ended it. The three left cost about a minute in
  all. The 140 that S2256's reader counted over 2026-12-26 and 27 lie before it but for those few. Without the refusal the section would go to a
  reviewer who is told to return an unlabeled figure as `NOT-REVIEWABLE`: a dispatch lost in place of a 15-second rerun.
- **What was kept back.** 189 runs were refused right after a refused one. In 77 of them the second told a later stage of one check, on the
  process rule: the rule alone was told first, then the six questions, then the history entries to read. The two runs lie 54, 29 and 5 minutes
  apart in all for the three commonest steps (`counts.txt`), the answering among them, so the saving is less than that.
- **A valid value refused.** A `rule` field in quotes, as a value with a colon in it is often written, was called not of the form.

## Method

`count.py` reads every transcript written to since the first day, keeps the builders' (a `BUILDER-BRIEF` in its opening), and sorts each refusal
by the words of its findings; `stages.py` sorts two refusals running by the stage each told. The 77: from the refusal's own words, rule
unsettled then questions gone (44) or open (2), field not of the form then questions gone (4) or open (5), questions gone (16) or open (6) then
entries left out. `stages.py` counts the first four together with a `none` weighed against no rule.

## What it does not show

- The first column's builders were kept by a narrower test of the opening, so its counts are a floor; its shares stand.
- A run whose output its builder cut short is sorted by what was left of it.
