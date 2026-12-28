# What the read bar costs and what it keeps out (S2538, with S2542), 2026-12-28

Late in a builder's context the bar at 8,000 bytes refused calls that cost more than the text they kept out. At 16,000 it halves the
refusals for about the same price, and sends none of these builders past the cap. The bar is not what fills more contexts.

How got: every `KIND=fix` builder of 15 turns or more, as in S2211. BEFORE is the 349 started from 2026-12-26T17:00Z to S2211's landing at
12-28T02:11Z, AFTER the 297 from then to about 17:30Z. `bar.py` writes a line a builder; `bands.py` and `cap.py` print the tables. Price is S2536's:
a token written to the cache 2, read again 0.05 a call, written by the model 5. A token is 3.3 bytes (a GUESS).

## Why S2211 was not enough

| a builder | before | after |
|---|---:|---:|
| turns with a read refused | 2.07 | 1.70 |
| refused under 100,000 tokens of context | 2.11 | 0.91 |
| refused past it, at 8,000 bytes | 0.49 | 1.21 |
| `WHOLE_READ_OK` given | 1.71 | 0.16 |
| builders past 300,000 tokens | 9.2% | 14.8% |

Its early bar did what it was for. The late one, which it left alone, refuses more than twice as often, while the escape went nearly out of use;
why, I did not find.

## What each refusal is worth, by the bytes asked

After S2211, in thousands of price a builder. KEPT OUT is the refused text less what was read back from the same files within 5 calls, and in
brackets by the end of the session. COST is the refusal's text, the command typed twice and, where the whole turn was refused, one more reading of the context.

| the bar, the bytes asked | refusals | kept out | cost |
|---|---:|---:|---:|
| 8,000, up to 10,000 | 137 | 0.49 (0.06) | 1.46 |
| 8,000, to 12,000 | 91 | 1.04 (0.69) | 0.87 |
| 8,000, to 16,000 | 78 | 0.93 (0.63) | 0.70 |
| 8,000, to 24,000 | 46 | 1.23 (0.97) | 0.37 |
| 24,000, to 30,000 | 82 | 2.53 (2.02) | 0.45 |
| 24,000, to 45,000 | 133 | 3.51 (2.26) | 0.74 |
| 24,000, past 45,000 | 49 | 0.15 (-0.89) | 0.34 |

So a refusal costs some 2.4 k of price, not the 20 k of S2536's 15.9 M over 786: that figure is the whole price of the calls that answered
one, and most would have been made anyway. Only 15% of the refusals stood in a turn where nothing else ran.

## The late bar moved, on the same refusals

| late bar | turns with a refusal | tokens more a builder | builders more past the cap | price let in / saved, M |
|---|---:|---:|---:|---:|
| 8,000 (as it was) | 1.70 | - | - | - |
| 12,000 | 1.09 | 669 | 0 | 0.67 / 0.69 |
| 16,000 | 0.88 | 1,027 | 0 | 1.03 / 0.90 |
| 24,000 | 0.75 | 1,383 | 0 | 1.43 / 1.01 |

16,000 is taken: the price stays about even, 0.4 k a builder of some 675 k. Past it a refusal keeps out about three times what it costs.

## Why more builders pass the cap

- **Not the bar.** Under one and the same bar the share was 8 of 87, 17 of 118 and 19 of 92 over three stretches of six hours on 12-28, and under
  the old one it ran from 0 of 12 to 13 of 45. It follows the tasks.
- What S2211 could have let in is small: 4,400 tokens more of reads a builder under 100,000, where the mean peak rose by 31,000.
- What grew beside it, tokens a builder: the rules 4,800 (cut openings fell, so more of them is read), what the model writes 5,100, `make decide` 2,300,
  code 2,100, process pages 2,000, plan sections 2,000. S2550 and S2554 hold the pages and the question lists.

## Limits

- A replay of old refusals: builders may ask for more at once under a higher bar. S2211's own replay said 0.87 turns, and 1.70 came.
- What a bar deters before the call is made is not seen. S2211's higher early bar is the only trial: reads there rose by 11%, on other tasks.
- "The same files" is matched by a path's name and folder, as in S1048.
