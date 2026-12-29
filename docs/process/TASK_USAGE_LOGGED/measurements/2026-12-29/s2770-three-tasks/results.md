# Where the tokens of three tasks went (S2770, evening of 2026-12-28)

The GM, 2026-12-28 10:55 PM ET, asked for the dearest task, the one at the 90th percentile and the middle one, and what in them could be improved.

**Price** is S2536's: tokens weighed at their list price, a fresh one 1, read from the cache 0.05, written to it 1.25 or 2, written by the
model 5. "k" and "M" are price unless they say tokens. The evening is the 106 tasks whose finished line in the usage log falls from
2026-12-28T21:00Z to 12-29T03:55Z (4 PM to 10:55 PM ET): 72.0 M in all, reviews and second builders with each.

## The answer

1. **One thing stands out that no task held: a wait of more than five minutes makes a builder pay for its whole context again.** It was a
   quarter of the 90th-percentile task and 9% of the dearest. Filed as S2771.
2. **The two dear tasks were dear because they were large.** Both read past 200,000 tokens before their first lasting edit, and both had to file part of
   their work as another task. The dearest was stopped at the context cap and needed a second builder.
3. **The middle task shows no single waste.** Its cost is spread over what it wrote, read and printed.

## The three tasks

The 90th percentile lies between two tasks, S2560 (1,406 k) and 532 T22 (1,402 k). T22 was read whole; S2560 is told below, since seven of its
eight builders only found that it was too early. The middle lies between S2736 (523 k) and S2570 (509 k); S2570 was read.

| part | dearest: 532 T24 | 90th percentile: 532 T22 | middle: S2570 | all 106 |
|---|---|---|---|---|
| price, k | 2,427 | 1,402 | 509 | 71,961 |
| builders, reviews, calls | 2, 1, 113 | 1, 0, 40 | 1, 0, 29 | 124, 75, - |
| written by the model | 21% | 18% | 30% | 24% |
| the same, carried on in the context | 11% | 8% | 12% | 11% |
| code and git output read | 22% | 32% | 7% | 17% |
| cache lost and written again | 9% | 25% | 0 | 2% |
| process pages | 3% | 2% | 13% | 9% |
| rules, brief, plan section | 6% | 4% | 6% | 7% |
| what editing scripts print | 4% | 2% | 18% | 7% |
| specs | 7% | 5% | 0 | 3% |
| the opening: harness, tools, agents | 6% | 3% | 7% | 5% |
| checks, hand-in, others | 7% | 3% | 7% | 7% |
| reviews | 4% | 0 | 0 | 9% |

## What each large item was, and what would have spared it

| task | item | k | what would have spared it | held by |
|---|---|---|---|---|
| T24 | the second builder, after the first passed 300,000 tokens | 1,098 | a smaller task; the reading again after a stop is at most 12% of such a builder | S2546, closed |
| T24 | 12 turns of reading before its first edit, to 222,000 tokens | 356 | the same; a list of files was tried and does not help | S2552, declined |
| T24 | the turn after two waits sent in one message, 5.8 minutes | 220 | one wait a message | **S2771** |
| T22 | 13 turns of reading to 218,000 tokens; its first edits were then taken back and a smaller part built | 426 | a smaller task | as above |
| T22 | the turn after checks sent together in one message, 5.9 minutes | 351 | one wait a message | **S2771** |
| T22 | the 27 turns past that, each reading about 250,000 tokens or more | 625 | a smaller context | the cap and its notices |
| S2570 | its scripts, for analysis and for edits, and what they printed | 92 | shorter output (a GUESS); all 106 spend 7% so | - |
| S2570 | the rule's `ident.json`, history and card | 66 | S2550 had landed; the builder opened them all the same | S2550, closed |

## Each finding, counted over the evening

- **Waits past five minutes.** Builders keep their cache five minutes since 21:10Z (4dbb4263f5). Of the 110 the runner started since 21:00Z
  that ran so, to 04:30Z, 10 waited longer at least once, 14 times in all, and wrote 2.63 M tokens again. Six of the evening's 106 tasks paid,
  1.7 M, 2.3% of its price. They waited in two ways: two or three waits of up to 170 s each in one message, which run one after
  another; and one call given up to 590 s.
  - **The five-minute cache is right all the same**: 25.4 M against 35.4 M at an hour, over the same calls.
  - **What is left to save**: 3.2 M over those 7.2 hours, some 10 M a day. Without 532 T38, which made more than half of it, 5 M a day.
- **Large contexts at the first edit.** The 8 builders at 200,000 tokens or more by then cost 8.1 M, 11% of the evening; 5 of them passed the cap. Of the 89
  under 150,000, 2 did. The cap's own record says the same (77% against 4%, 2026-12-22). No saving is worked out: how much a smaller cut of the same
  work costs is not known.
- **Second and later builders**: 6.7 M, 9.3%. S2546 read these and found little in them that is read twice.
- **Reviews**: 6.2 M, 8.6%: plan reviews 3.2, the check of the process rule 2.8. Plan reviews alone were 15.7% of the day before (S2536).
- **Calls after a refused or failed one**: 6.2 M, 8.7%, most of which would have been made anyway (S2538).
- **Turns that only waited**: 1.3 M, 1.8%.

## Seen, and not filed

- **S2560's early starts**: a task held until a date was started again before it 11 times on 2026-12-28, 10 of them for nothing, 1.3 M in the day. A
  hold ends when the task's file changes, and the session was writing in those files. None fell in the evening, so by the rule of this task no task is filed.
- **Already built**: five builders of the evening found their task done (S2685, S2709, S2660, S2466, S2477), 0.7 M. I found no one cause.
- **Waits not written down**: 532 T47, T26, T64 and T62 each found only by reading that they wait on another task, 1.0 M. Their waits are written now.

## How it was measured

`split.py` of `../../2026-12-28/s2536-tokens` over 2026-12-27T16:00:00 to 12-29T04:30:00 writes `$OUT/runs.jsonl`, a line a run; then, with `OUT` set,
`rank.py` (the tasks by price), `turns.py '532 T24'` (one task, turn by turn), `three.py` (the first table, the cache), `count.py` and `more.py` (the
evening's counts), `ttl.py 2026-12-28T04:00:00` (each cache lost) and `early.py` (starts before their time).

- **Beside another total**: tokens of T22 and S2570 equal the usage log's (9.40 M, 3.41 M); T24 has 20.68 M here and 21.01 M there.
- **By hand**: every turn's call, size and price of the three tasks was read, not each word of their transcripts; and the calls before all 13 cache losses that `ttl.py` lists.
- **Left out**: the coordinating session and the desk's helpers, which belong to no one task; tasks still at work at 03:55Z.
- **Kinds are by pattern**, as in S2536: an editing script that also reads counts as editing. "First edit" is by pattern too.
- **Moves with time**: a day's saving is seven hours times 3.3, one evening's work and builder count (GUESS that other hours are alike).
