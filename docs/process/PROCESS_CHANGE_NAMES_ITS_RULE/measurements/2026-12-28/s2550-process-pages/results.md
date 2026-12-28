# Which process pages builders open (S2550, 2026-12-28)

**Figures.** measured 2026-12-28 (the builders' transcripts from 2026-12-27T16:00Z to 12-28T16:00Z, 409 runs, by S2536's `split.py` and `own.py`
here). Price is S2536's: a token written to the cache 2, read again 0.05 at each later call. Tokens are characters / 3.3 (a GUESS).

- **The rule's own pages**: of 347 builders whose task named a rule, 296 opened its card, history or `ident.json`, or ran `make rule-history`. History
  2.43 M, `ident.json` 1.27, card 0.89, `make rule-history` 0.88: 5.5 M a day. `make plan-section` can hold what these were opened for.
- **What showing it costs**: 7,346 bytes a task at the mean, 7,675 in the middle and 20,131 at most, for 329 of 369 runs of standalone tasks: 2.6 M a day (the
  new `shown` run on each). Before, 2,985 at the mean over 182 open tasks, some 1.1 M. So it adds 1.5 M, and saves 4.0 M a day at most, 0.9% of
  the day's price. The calls themselves are not in this.
- **The checklist's page**, `tooling-checklist.md`: 177 calls, 0.64 M, which question 3 sent builders to for one table.
- **What is left**: other decisions' pages 4.2 M, measurement records of the own decision 1.1, the question lists 1.2, and 4.5 M of commands too long to be placed.
- **Not shown**: that builders stop opening the pages. The looks of S2550 count that.

What `own.py` printed:

```
409 runs, 347 with a rule named, 296 of them opened its card, history or ident.json, or ran make rule-history
  4.53 M    607 calls in  255 runs  no decision: ?
  2.43 M    267 calls in  261 runs  OWN history
  1.73 M    177 calls in  206 runs  OWN rest
  1.27 M    109 calls in  199 runs  OWN ident.json
  1.23 M    151 calls in  191 runs  another rest
  1.20 M    154 calls in  121 runs  no decision: question-lists
  1.12 M    143 calls in   86 runs  OWN measurements
  1.10 M    165 calls in  162 runs  no decision: *
  0.91 M    124 calls in  149 runs  another card
  0.91 M    129 calls in  136 runs  another history
  0.89 M     86 calls in  159 runs  OWN card
  0.88 M    102 calls in   89 runs  no decision: rule-history
  0.66 M    107 calls in  106 runs  no decision: tooling-checklist.md
  0.66 M     69 calls in   47 runs  another measurements
  0.53 M     65 calls in   60 runs  no decision: audits
  0.47 M     57 calls in   81 runs  another ident.json
  0.29 M     35 calls in   37 runs  no decision: 
  0.24 M     27 calls in   23 runs  no decision: reviewer-notes
  0.20 M     16 calls in   23 runs  no decision: builder-step-checklist.md
  0.19 M     21 calls in   18 runs  no decision: measurement
  0.16 M     17 calls in   18 runs  no decision: placement-checklist.md
  0.14 M     20 calls in   37 runs  no decision: process-format.md
  0.08 M     10 calls in   14 runs  no decision: feature-work
  0.05 M      8 calls in    6 runs  no decision: coverage.jsonl
  0.04 M     11 calls in   18 runs  no decision: *.md
  0.04 M      3 calls in    3 runs  no decision: question
```
