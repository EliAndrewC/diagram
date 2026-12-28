# S2475: what holds a task's turns up, and how a closed speed task was judged

Taken 2026-12-28 to 22:12Z, from the kept looks (`l7r-lane/pace.jsonl`), the usage log and the builders' transcripts.

## The judging

S2220 reached `develop` at 02:57Z. The look of 06:19Z was the first to see it closed: 85 tasks at 35.9 turns.

| that look counted | before | after | ratio |
|---|---:|---:|---:|
| before (as judged) | 51.4 | 49.9 | 0.97 |
| on neither side (taken) | 54.3 | 49.9 | 0.92 |
| after | 54.3 | 44.3 | 0.82 |

Under 0.9 is fallen. Replayed over the 21 kept verdicts on a task's figure, the old rule gives each as recorded; the new one changes two, S2002
(`paper-turns`, 11.9 to 10.1) and S2230 (`check-runs`, 6.2 to 5.2), both to fallen. The verdicts on promotion's figures and the tests' were not replayed.
The looks kept before S2196 landed (2026-12-27) read up to 23% low in turns by its own recount, so every before here is somewhat low too.

## The turns

- 48.1 a task over the 84 tasks of 18:23Z to 22:12Z; 49.1 over the 69 before them.
- Held to one mix of sizes, the 212 tasks of the looks after 06:30Z against the 524 before: 0.87 by code lines in the bands of `.settings/pace.json`
  (95% 0.77 to 0.98), 0.87 with the largest band cut in two (0.77 to 0.97), 0.99 by files changed (0.86 to 1.15). All three tried are here: whether turns
  fell at one size is not settled.
- Fix builders of 15 turns or more: 35.9 turns each (171, from 2026-12-27 to the landing), 30.3 (136, since 16:08Z of 2026-12-28), sizes not held alike.
- Of the turns from 18:23Z: builders 3,082, plan reviews 481, `rule-check` 357 (37 runs of 9.6, an agent new that day), the arbiter 18, one helper 29.
- 303 calls refused over 137 builders since 16:08Z: 162 by the read bar, 30 for a guard file written from the shell, 29 past the context cap, 22 for
  uncommitted work.
