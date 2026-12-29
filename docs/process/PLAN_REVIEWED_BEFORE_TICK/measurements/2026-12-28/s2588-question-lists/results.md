# What a plan review of a large fix would save and lose without the question lists (S2588, 2026-12-28)

**Not built.** It would save some 1.6 to 2.0 M of price a day (GUESS: half the price, S2583's), under the 3 M set for it, and not the 9 M it was filed at.
And it stands at or over the GM's bar for keeping a review: 2 to 5 of 38 first rounds found a serious fault by a list's answer, 5 to 13%, where 5% keeps it.

The proposal had two halves. "Opens no history" is in force already: since S2592 `rule-check` judges the process rule and what was tried before.
What was left to weigh is "opens no question list".

## What it would save

| | first rounds | price each, k |
|---|---|---|
| on Opus, the rule with it, most of the day | 35 | 275 |
| on Sonnet, the rule apart (S2592, S2609), such work | 3 | 69 |
| the same, work of every type | 18 | 79 (65 to 92 by chance) |

- 38 first rounds of large fixes and speed-ups that change no rule began from 2026-12-28 02:15Z to 12-29 00:30Z, 41 a day. At 79 k all of them are 3.2 M a day.
- At the pace of S2583's hours, 02:15Z to 17:00Z, 31 of them, it is 50 a day and 4.0 M. Half is 1.6 to 2.0 M.
- So no cut to this review alone saves 3 M, short of ending most of it.

## What it would lose

Of the 38, 21 refused at least one answer to a list. Each refusal was read, and for those that name a wrong outcome the builder's report and section too.

| what the list's answer led to | rounds | which |
|---|---|---|
| a serious fault mended or filed | 5, 13% (6 to 27% by chance) | S2056, S2063, S2074, S2075, S2090 |
| an edge case, or a test it lacked | 3, 8% | S2055, S2089, S2621 |
| words, or a count put right | 12 | S1384, S2344, S2345, S2348, S2365, S2373, S2103, S2511, S2614, S2617, S2632, 532 T09 |
| nothing that the design's own refusal had not said | 1 | S2662 |

The five:

- **S2056** (Hook 8): a third reader still had the fault, so the refusal that the task was filed for came back. Mended.
- **S2063** (Hook 8): a script's write of the GM's own `TO-DOWNLOAD.md` passes unseen, and git keeps no copy of the GM's marks. Filed as S2383.
- **S2074** (Hook 8): `mkdir -m 755`, `touch --date` and `truncate --size` were misread by the same cause, and correct work was moved. Mended.
- **S2075, S2090** (Hook 7): a search with no time limit could outlast the 600 s that all the guards of a call share, and end every one of them. Each is stopped at 10 s now.

**5 or 2.** The first three are the same fault left standing elsewhere. A reviewer told to look for what is left out might find such a thing without the list; the last two
come of a question about time limits, and nothing else in the review asks it. So 2 is the least it would lose: 5% (1 to 17%), on the bar and not under it.

**Speed-ups alone** are the one sort where no refused answer changed what was built: 0 of 13 rounds, 6 with one refused (chance allows 23%). A review without
the list there would save some 0.5 M a day, so it is not built either.

## How it was measured, and what it does not hold

    ../../../../PROCESS_CHANGE_NAMES_ITS_RULE/measurements/2026-12-28/s2568-after/runs.py 2026-12-26T00:00:00 2026-12-29T00:30:00 runs.jsonl
    pop.py runs.jsonl 2026-12-28T02:15:00 2026-12-29T00:30:00 words     # each first round, its price, and each list answer refused
    sonnet.py runs.jsonl                                                # the price of a first round on Sonnet

- Price is S2536's: fresh tokens of Opus. A large change is one that says no `**Small change.**`; Hook, Lane, Check, Task handling, Review and speed-ups are counted, by S2583's rows.
- **One reader's judgment**, checked by nobody else. "Serious" is S1836's: work stopped, a wrong result, something lost, or a guard that lets through what it must refuse; in doubt, serious.
- **35 of the 38 were Opus's.** What Sonnet finds by the lists is not known: 3 rounds are too few. S2645 compares the two.
- **Left out**: 97 first rounds of 2026-12-26, 37 with a list's answer refused. Changes of 50 to 99 lines were still reviewed then, and the count does not tell them apart.
- The finds S2565 names, S2345's and S2348's, came of earlier attempts and reasons. They are `rule-check`'s now, and S2561 weighs that.
