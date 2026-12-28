# Where a task's tokens go, and what they should be (S2536, 2026-12-28)

The GM, 2026-12-28 11:32 AM ET: "token savings should be the highest priority thing right now".

**Price** here is what the usage log's report weighs by: each token at its list price against a fresh one. Read from the cache 0.05, written
to it 1.25 (kept 5 minutes) or 2 (an hour), written by the model 5. Opus 5.6 costs what 5.5 does (Anthropic's pricing page, 2026-12-28).
The day is 2026-12-27T16:00Z to 12-28T16:00Z: 2,126 runs, 22,517 calls, 461.9 M of price. "M" below is price unless it says tokens.

## The answer

1. **What enters a context costs most, not reading it again.** The task's line said the second. Of a builder's price 46% is writing new
   text to the cache, 32% reading it again, 22% what the model writes. Fewer turns help less than fewer words read and written.
2. **A builder's run costs some three times what its work needs.** The middle task's 749 k against 241 k, worked out below.
3. **The dearest thing that is not building is the review of a process rule.** Plan reviews are 72.7 M, 15.7% of the day. A middle one
   cost 40 k on 12-25 and 249 k on 12-28, for 13 calls in place of 4.

## Who spent the day

| who | runs | price M | share | a middle run k |
|---|---|---|---|---|
| builders | 409 | 314.1 | 68.0% | 675 |
| plan reviews | 280 | 72.7 | 15.7% | 229 |
| the desk's helpers | 90 | 22.9 | 5.0% | 225 |
| measure-reader | 54 | 10.0 | 2.2% | 169 |
| pace-look | 13 | 9.7 | 2.1% | 736 |
| the coordinating session | 2 | 6.5 | 1.4% | - |
| coverage-check | 21 | 6.3 | 1.4% | 296 |
| builder-step-check | 29 | 5.5 | 1.2% | 158 |
| all others, checks of another project's pages among them | - | 14.2 | 3.1% | - |

## What a builder's price is made of

Each block that enters a context pays its writing once and its reading in every later call; `split.py` follows each to the end of its run.

| part | tokens entering, k a run | M a day | of the day | what it should be, M | from what |
|---|---|---|---|---|---|
| what the model writes | - | 68.5 | 14.8% | not known | a trial of effort says |
| the same, carried on | 33.3 | 40.5 | 8.8% | not known | the same |
| code read | 32.2 | 45.5 | 9.9% | 20 (GUESS) | half the price of named reads is for files never edited |
| rules, brief, plan section | 26.8 | 35.8 | 7.8% | 18 (GUESS) | the question lists of small changes, and the rows S2531 to S2535 |
| process pages | 24.9 | 32.0 | 6.9% | 6 (GUESS) | a card's line, its entries on the same trouble, one example: 5 k |
| the opening: harness, tools, agents | 27.3 | 24.2 | 5.2% | 18 | some 50 agents listed, one needed |
| what editing scripts print | 16.8 | 20.1 | 6.4% of builders | - | |
| git, specs, other commands | 22.1 | 29.2 | 9.3% of builders | - | |
| checks, hand-in, decide, guard messages, filing | 15.0 | 16.0 | 5.1% of builders | - | near what they need |

**The middle task, worked out (S1805: 25 calls, 224 k of context, 749 k).** It needed the opening (19 k of price), 12 k tokens of rules, 3 k of
section, 25 k of the code, tests and card it changed, 3 k of checks and 12 k of its own words, 55 k written at 2: 110 k. Read again over 14
calls at a mean of 60 k: 42 k. Written by the model, 14 k at 5: 70 k. In all 241 k (its parts are GUESSES). It stood at 122 k of context by its sixth call and
made its first edit in the tenth, at 177 k. The two beside it, S2094 (732 k) and S2165 (875 k), did the same: 145 k at the first edit, 27 calls
and five test runs refused or failed; and 112 k before S2165 wrote its first script.

**Across the parts**

- A task's second or later builder: 67 runs, 50.3 M, 10.9% of the day. Each costs what a first one does.
- Refused or failed calls: 11.0% of the builders' price goes to the calls that answer them. The largest is the read bar: 786 refusals, 3.4% of
  the day, 1.9 a run. S2538 holds it. Next: a guard file written from the shell 0.6%, the context cap 0.4%.
- A cache kept an hour is right for a builder: at 5 minutes it saves 51.7 M on writes and loses 51.0 M in its 204 long gaps. For the other agents
  the runner starts it is not: they would save some 10 M, 2.2% of the day.

## What the reviews changed

Twenty plan reviews, drawn evenly over 2026-12-26 to 28: 13 CLEAR and 7 BLOCKED. Of the 7, five judged a process rule and asked for an
earlier attempt to be named in an answer, and two found a plan narrower than the request, or a rule of it too loose. No code was changed for the five; for the two that was not followed.

Of all 635 reviews since 12-26 that speak of a process rule, 167 blocked: 81 on the earlier attempts, and 9 whose words name code (counted by
pattern, not read). What they read is mostly histories: 50.6 k tokens a review.

Twenty watching agents, drawn the same way: 14 of the desk's helpers, 1 pace-look, 5 builder-step-checks.

- **The desk**: 7 of 14 found the item closed by another hand, or the stall over by itself. The other 7 mended, filed or answered something.
- **pace-look**: called every figure whose answer I read chance, for 743 k. One case; its other 12 were not read.
- **builder-step-check**: each ruled. One ADOPT, three with a REFUSE or a failed answer, one whose verdict was cut off in what I read.

## The tasks filed, largest first

| gap | M a day | task |
|---|---|---|
| a rule's review: every change, by its own search | 58 | S2544 |
| a second builder that begins from nothing | up to 50 | S2546 |
| what builders write, and its carrying | a trial says | S2548 |
| process pages | 26 (GUESS) | S2550 |
| code read and never edited | 24, pages among them | S2552 |
| the desk's needless helpers | 11 | S2555 |
| headless agents: cache life, agents listed | 10 and 5.5 | S2556 |
| question lists printed to those who delete them | 7.3 at most | S2554 |

## Settings that could save at once

- `builder-read-bar` is the only one found: its refusals cost 15.9 M a day. Whether 24,000 throughout, or 0, saves on the whole was not
  measured: a higher bar lets more text in. It is a trial, and cheap to undo.
- Not `builder-context-cap`: a builder it stops costs a second one, some 750 k.
- No setting turns down the reviews of process rules or the desk's helpers: both need the tasks above.

## How it was measured

`split.py <SINCE> <UNTIL> <runs>` reads every transcript that Claude Code still keeps, once a message, and writes a line a run; `tables.py`,
`ttl.py`, `levers.py`, `things.py` and `reds.py` read those lines. `tables.txt` holds what they printed for the day.

- **Beside another total**: the calls of 12-28 04:00Z to 16:00Z come to 328.1 M here and 340.5 M in the usage log's hours, 4% apart.
- **By hand**: every call of S1805, S2094 and S2165, and the last words of the 40 agents.
- **Left out**: runs begun before the window and still at work in it; in the listing by thing, commands that name more than six files.
- **Kinds are by pattern**: a script that reads and edits counts as editing, so reading is under-counted.
- **Not held**: whether the weekly limit weighs tokens as the price list does. On 12-28 the week went from 2% to 31% in 12 hours while the log
  counted 340 M, some 12 M a point.
