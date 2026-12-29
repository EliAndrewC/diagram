# `model-and-effort`: what an agent or a builder runs on

Load this file when: you move `builder-model`, `test-mends-model`, `builder-effort` or an agent's row (`make agent-model`), or read how such a move went.

<!-- PROCESS: CHECK_AGENT_PINS_ITS_TIER.judged_by_sheet -->
One sheet for them all, asked for by the GM on 2026-12-28. Answer the seven questions, a line each, in the reason of the move or the
results of its reading. A task that reads a move names this page and keeps no list of its own.

| figure | part | command | counts from |
|---|---|---|---|
| price of a finished task, all its builders and reviews in it, in thousands of tokens weighed by price | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 15% (GUESS, S2548) |
| middle minutes of a compiled task, take to hand-in | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: put out of promotion for a red | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |

The price judges here, not the tasks landed, which a model or an effort hardly moves and the count of builders does. It never settles a
move alone: lower beside something plainly worse is a trade, written with both figures (`NO_SINGLE_MEASURE_IS_THE_AIM.trade_stated`).

## The seven questions

1. **What do the figures say?** The three above and these. A side too small to tell says so.

   | of | must not get worse | from |
   |---|---|---|
   | a builder | bugs filed against its tasks within three days, reds, second builders: each by itself (below) | `trouble.py <side> <side>` (below) |
   | a check | serious faults missed, under 5%; edge cases missed, under 20%; false blocks, held to the same two bars by what they stop | the same cases on the old tier: `scripts/gates/karo-gate.sh measure model-trial`, or live runs read by both |
   | a check | the price of the work it judged, repeat rounds and all, not of one run | the task's lines of `/diagram/.git/karo-events/usage/usage.jsonl` |

   A builder's trouble is of kinds that weigh differently, the worst first. Each has its own count and its own bar; one percentage of them
   all is never the verdict (the GM, 2026-12-28). The bars are GUESSES, the rates those of 776 tasks before low effort.

   | kind | before | worse when | why |
   |---|---|---|---|
   | a bug that broke what others rely on, found after landing | of 40 of those below, read, none severe: under 1.6% (S2560) | 1 more of a hundred tasks; every case is read | nothing caught it |
   | any other bug filed after | 175 with the kind above, 23% | 5 more of a hundred | it costs a task |
   | a red that found broken behavior | 13 with the kind below, 1.7% | 2 more of a hundred | caught in time, but others waited |
   | a red mended in the test or the paperwork | in the 13 above | 5 more of a hundred | a short repair |
   | a second builder | 122, 16% | by itself never: its cost is in the price and the minutes | the work still came out right |

   Give both sides the same three days to be filed against, and count beside a check's misses what two runs of the old tier disagree on.
2. **What causes the trouble?** Set it out by lines changed (each size read by itself, never by ranges), by type and by crate or folder, each
   beside the same size, type and place before. Say which places always gave trouble and which began to. Then read the cases: a second builder
   may only have waited for a verdict.
3. **Would better words have told it?** Before a dearer tier: what was missed, and would a brief, a checklist or a card have said it? Mend that
   once and run the same cases again. Then the dearer tier for that place, size or type alone; for everything last.
4. **Was one thing changed?** Model or effort, never both at once. Name what else moved in those hours (`make trials`).
5. **Moved ahead of its trial?** Allowed. Its reason says so, and names the task that reads it and at what count of tasks or runs.
6. **Is it a repair, or work that others wait on?** Weigh it apart: a slip there costs everyone. A builder that mends a red keeps the session's tier, but the first one of a red in tests alone (S2860).
7. **Was it tried before, and under what conditions?** The list below, and `make agent-model`, which shows each agent's last.

`trouble.py` is in `docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/s2647-model-effort-sheet/`; its head says what a side is. The page
beside it, `results.md`, is this sheet filled in twice.

## Span

Look after: 24 hours (GUESS), taken by itself for the two builders' settings; it is a first word and rarely sure.

What settles a builder's move is two arms side by side: 15% of price takes some 234 to 342 finished tasks an arm, 30% some 42 (S2548, S2596).
<!-- PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial -->
**A check's or a helper's trial starts with TEN cases** (the GM, 2026-12-29: "If we did 10 samples and all of them were good then that's good enough IMO"). Take the hard
ones, whose right answer is known: past faults the old tier found, not cases where nothing was wrong. All ten right: the move stands, and its live runs are
read by the look after. One or more wrong: ten others, twenty in all, better words first where they would have told it (question 3), and the bars are read on
the twenty. No more than twenty before a move: 0 of 10 still leaves room for a true miss of 1 in 4, and 0 of 20 for 1 in 7, so it is the live runs that
settle a rare fault, at no cost of their own. S2644 read 60 at two efforts and cost 4.45 M of price, for one miss at each.
A check whose verdicts differ from run to run is read by three runs a case on each tier (`model-trial` starts the first alone, and so does a script of your own), or the live runs its row's task names.

## Other settings that do affect a trial of it

- `builder-model`: a Sonnet token counts at half, so the price of a task moves with it.
- `test-mends-model`, `test-mends-effort`: which builders of a red are on Sonnet, and at what effort.
- `builder-effort`: it moves what a builder writes, and so the price and the minutes.
- `small-change-lines`: it says which tasks carry a plan review, whose price is in theirs.

Looked at and left off: `builders` and `compiler-places`, which move the minutes and not the price; name them under question 4.

## Past trials

| when | what | conditions | answer |
|---|---|---|---|
| 2026-09-29 (feature 293) | a session's effort, `xhigh` against medium | two real tasks, sessions and not builders, on Opus 5.5 | 2 to 3 times the tokens, 3 times the time; research no better, code better by the GM's reading; medium kept |
| 2026-09 to 11 | checks on Sonnet, and Opus at medium | before the checklists, older Sonnets | most missed known faults: `docs/process/feature-work/part-2.md`, "Models tried" |
| 2026-12-28, S2582 | checks on Sonnet 5.6 | with checklists; one to eight cases a check | plan review passed 9 of 9; the step check refused a sound page in 5 of 6; the note check missed one item in 3 of 4 |
| 2026-12-28, S2625 | the step check on Sonnet again, its words mended | a program weighs the figures first; 15 steps | one verdict a step in 6 of 6 runs, as Opus gave: better words did it |
| 2026-12-28 on, S2548 | builders, low against medium | by turns some two hours, then low for all but repairs; 78 tasks on low against 776 before | 24% less in price at the same sizes, no trouble shown to be worse: low stands (S2560); bugs found late: S2723 |
| 2026-12-28 on, S2596 | small tooling changes on Sonnet | by turns; Sonnet at medium, the other arm mostly at low since the cut-over | open: S2606 |
| 2026-12-29, S2644 | `measure-reader`, low against medium | 60 kept figures read again at both, those that differ worked by hand | 23% less in price; one serious case of 36 missed at each: low stands |
| 2026-12-29 on, S2778 | `session-desk`, low against medium | ahead of its reading: it cannot be replayed; 94 runs at medium to compare | open: S2782 |
| 2026-12-29 on, S2860 | builders that mend failing tests on Sonnet, low against medium | ahead of its trial; past repairs mended by reading and editing alone | low as good as medium on 5 reds, both failed a sixth: low. The live runs: S2876 |
| 2026-12-29 on, S2864 | builders of tasks marked `mechanical: yes` on Sonnet | ahead of its trial, at the GM's word; Sonnet at medium | open: S2868, ten built again and the live runs |
| 2026-12-28 on, S2609 | plan review on Sonnet | ahead of its trial; one in ten read on Opus too | open: S2645 |

The builders' two settings since: `make trials SET=<setting>`.
