# A mean read over few builders (S2620), 2026-12-28 at about 22:20 UTC

S2538's `unbroken` was filed as a miss by chance: 17 builders, a standard error of 24 thousand bytes, 8 past the line.

How got: `python3 -I past.py` and `python3 -I hours.py` over the transcripts of every `KIND=fix` builder of 15 turns or more, cut at the time of
each look. They count bytes where `make builder-turns` counts them, and come within 1% of what the looks recorded.

| look | builders | mean | standard error | line | within two of it |
|---|---:|---:|---:|---:|---|
| S2538 look 1, thousand bytes read late | 17 | 137.78 | 24.37 | 130 | yes |
| S2246 look 1, turns with a read refused | 18 | 1.22 | 0.26 | 1.2 | yes |
| the same, all since to 22:19Z | 84 | 0.83 | 0.08 | 1.2 | good |
| S2211 look 1, turns with a read refused | 272 | 1.71 | 0.08 | 1.2 | no, a miss |

Thousand bytes read late, a builder, by the size of the read:

| builders started | builders | mean | standard deviation | to 8,000 | to 16,000 | past it |
|---|---:|---:|---:|---:|---:|---:|
| before S2211 | 350 | 82.1 | 85.9 | 46.8 | 26.8 | 8.5 |
| S2211 to S2538 | 300 | 106.3 | 74.3 | 54.8 | 35.1 | 16.3 |
| since S2538 | 105 | 85.0 | 81.1 | 25.3 | 40.2 | 19.5 |

One-hour looks (64 minutes, a start each half hour) from 2026-12-26T17:00Z to S2538's landing: 71 held a builder, 10 stood over 130, and 3
by more than two standard errors.

Limits: the looks overlap, so 71 are fewer than 71 trials; builders at work together share the kind of task, so the true scatter is wider than
the standard error says. The builders since S2538 include some still at work.
