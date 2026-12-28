# What S2544's bundle saves of a rule review's price (S2568, 2026-12-28)

**No saving shows, and a halving is ruled out.** A plan review with its rule, on Opus, costs 270 k in the middle with the new bundle and 256 k
with the old: 1.06 times as much, 0.80 to 1.21 by chance (95%). S2544 hoped for some 10 M a day (GUESS), about a seventh of these reviews'
price; 12 runs cannot tell so small a saving from none. First verdicts still find attempts left out, as often as before.

What did cut the price is S2592, the same evening: the rule is judged by `rule-check` on Sonnet, 107 k in the middle.

## Why 12 runs and not 30

The bundle reached `staging` at 2026-12-28T17:09Z. S2592 took the rule out of the plan review some 90 minutes later, so no thirteenth will come.
`rule-check` is given the same bundle: with its 24 full runs, 36 reviews have had it. They are kept apart below, since their model or their
share of the work differs.

## The figures

Runs from 2026-12-27T16:00Z to 2026-12-28T21:02Z that judged a process rule. Price k in fresh tokens of Opus, by S2536's `split.py`.

| what was judged, by whom | bundle | runs | middle price k | calls | process pages k | opened a history | which printed, KB |
|---|---|---|---|---|---|---|---|
| a plan with its rule, Opus | old | 193 | 256 | 13 | 83 | 179 (93%) | 41.5 |
| the same | **new** | 12 | **270** | 12.5 | 55 | 7 (58%) | 8.8 |
| the rule alone, Opus | old | 50 | 160 | 10 | 79 | 46 (92%) | 42.9 |
| the rule alone, Opus, as second reader | **new** | 5 | **161** | 10 | 59 | 5 | 40.3 |
| the rule alone, Sonnet | **new** | 19 | **107** | 12 | 28 | 19 | 11.5 |
| a later round, on the last verdict's points, Opus | - | 19 | 86 | 7 | 17 | 15 | 12.3 |
| the same, Sonnet | - | 9 | 51 | 6 | 2 | 7 | 5.3 |

- **The bundle did what it was built for, in part.** A plan's reviewer prints a fifth of the history it did, and process pages cost it 28 k less.
  The mean run saves 22 k there and spends 18 k more on other commands, which is where a command that names only the bundle's own files is counted.
  So the entries are paid for in another place (a reading of the figures; the commands were not taken apart).
- **31 of the 36 still opened a history.** The MANIFEST says "open no entry yet", and most opened one while they still searched for earlier attempts, before
  `open-last.md`. S2544's own line, above half a miss, is passed: its `Reopens` case has come.
- **Sonnet's 107 k is 0.67 of Opus's 160 k** (0.50 to 0.79). That is the model and the agent's own page together with the bundle, and no figure of S2544's.
- S2568's title has 249 k and 132 k for the old form. Those are S2536's day, later rounds with the full ones, and changes judged after landing
  set apart; here they are the other way round.

## Whether first verdicts still find attempts left out

| a task's first verdict, `standalone-tasks` | tasks | blocked on attempts |
|---|---|---|
| old bundle | 98 | 55 (56%) |
| new bundle, Opus with the plan | 3 | 2 |
| new bundle, `rule-check` on Sonnet | 18 | 9 |
| new bundle, both | 21 | 11 (52%; 32 to 72% by chance) |

It stands well above S2544's line of one in four. A small loss would not show in 21.

## What it means for S2561, one change in five judged

S2565 put the lot's saving at 31 M a day at most. Of that, 20.3 M was the rule judged before the hand-in, at Opus's price. Now:

- `rule-check` on Sonnet took 2.50 M for 19 tasks from 18:54Z to 21:02Z, all rounds: 132 k a task. Opus's second reads, 0.92 M, are S2592's trial
  and end with it.
- 89 tasks had a first verdict on 12-27 and 117 on 12-28 up to 21:02Z. At that pace it is 12 to 15 M a day, and four fifths of it 9 to 12 M (GUESS:
  two hours' price, laid on two days' count).
- **So the lot would save some 9 to 12 M a day there, about half of what S2565 told.** The changes judged after landing, 11.0 M of the 31, have changed
  too (S2587, S2601) and were not measured again.
- What it gives up is as S2565 found: 4 of 20 blocks changed what was built.

## How it was measured, and what it does not hold

    runs.py 2026-12-27T16:00:00 2026-12-28T21:02:00 runs.jsonl
    compare.py runs.jsonl /diagram/.git/l7r-plan-reviews/standalone-tasks.json      # it goes on growing: a later run counts more first verdicts

- **`saved.py` (S2565) is not to be used**: it tells old from new by the MANIFEST on the disk, and a later round writes the same folder again. It gave 12
  new and 29 old for these hours, the 29 being reviews that judge no rule any more. `runs.py` takes the MANIFEST from the transcript.
- **What else changed between the two sides**: the tasks themselves. The 12 are rounds of only five tasks (S2555, S2586, S2592, 532 T03 and T04), all
  large. The old side's last five hours alone, 66 runs, have a middle of 261 k.
- **Left out**: 50 runs that judged no rule, or whose MANIFEST the transcript does not show. A review still at work at 21:02Z counts at what it had spent.
- The ranges are from 4,000 redraws (`compare.py`), and the share's by Wilson. Runs of one task are not independent, so the true ranges are wider.
