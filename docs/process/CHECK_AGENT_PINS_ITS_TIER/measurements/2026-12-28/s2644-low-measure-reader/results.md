# `measure-reader` at low effort (S2644, 2026-12-29)

`.settings/sheets/model-and-effort.md`, filled in. Sixty figures the agent had settled at medium in the looks after a landing, 20 of each verdict drawn by chance
(of 586 good, 71 missed, 21 damage), were read again at low and at medium. The kept verdict was not on the page, and the page forbade looking for it.
Each case where any reading differed was worked out by hand. `verdicts.txt` holds every verdict; prices are in fresh tokens by `price.py` of S2582.

**Verdict**: low stands. It costs 23% less on the same cases, and it is inside both of the GM's bars. The trial is too small to show that
its serious misses are under 5%, or that medium's are.

## The seven questions

1. **Figures.** A serious fault is a miss or a damage read as good.

   | | low | medium, read again |
   |---|---|---|
   | gave the kept verdict | 48 of 60 | 48 of 60 |
   | serious faults, of the 36 cases that were a miss or a damage once worked by hand | 1, 2.8% (S2096) | 1, 2.8% (S2544) |
   | other differences where the reading was wrong, of 60 | 1, 1.7% (S2203) | 0 |
   | price of the ten pages | 1,178 k | 1,532 k |
   | minutes a page, middle | 7.2 | 9.4 |

   Low over medium in price: 0.77, 95% range 0.66 to 0.90 by pages drawn again. Without page 8, the dearest at medium, 0.83. One miss in 36
   leaves room for some 15% (the 95% bound), on either side.
2. **What causes the trouble.** S2096: low's filter for "counts a finding" knew the words of some checks and not `1 MISSING`, and it did not look at the rows
   the filter dropped. S2203: it took the three examples in brackets for the whole of "a reason another start gave". S2544, at medium: it counted the
   runs of `spec-fidelity`, where process rules have been judged by `rule-check` since S2592.
3. **Better words.** Not mended: it is inside the bars, and new words would owe a trial of their own. The first to try, if a bar is passed: "before
   you answer 0, read some of what your filter left out".
4. **One thing changed.** The effort. Both arms had the same pages, tree and flags, low first (from 04:30Z, medium from 05:08Z).
5. **Ahead of its trial.** Set in this tree before it was read, as the GM allowed; it is live once it lands.
6. **A repair, or work others wait on?** Neither. A figure wrongly good leaves a bad change standing until the next look.
7. **Before.** No agent had been tried below medium. Builders have been on low since 2026-12-28 (S2560).

## The cases worked by hand

| case | kept | low | medium again | right |
|---|---|---|---|---|
| S2096 `works` | missed | good | missed | missed: a row of `2026-12-144.md` says PASS over "1 MISSING one limit" |
| S2544 `works` | missed | missed | good | missed: the reviews of a process rule are `rule-check`'s |
| S2203 `works` | missed | early | missed | missed: each refusal says that the runner's own start works the task |
| S1330 `unbroken` | damage | good | good | good: `build-slot.sh` is on no list of guard files |
| S2099 `works` | missed | good | good | good: the writes that passed were in pool trees after S2220, which frees them there |
| S2320 `unbroken` | damage | early | early | early: the checks had been told of the file; the pick of tests misread it (S2562) |
| S1309 `unbroken` | damage | nothing | nothing | nothing: no check of a page's record ran in that time |
| S2351 `unbroken` | damage | missed | missed | missed: 2 of 102 hand-ins, not of 96, so under twice its line |
| S2688 `unbroken` | missed | damage | damage | damage: 1 of 8 tasks; the kept count had 7 |
| S1311, S1339 `unbroken`, S1414 `works`, S1422 `unbroken` | good | nothing | nothing | nothing: a 0 with no occasion for it |
| S1248 `works` | missed | missed | unread | missed; the log had been cut down by the time medium read it |

Of the 40 kept as a miss or a damage, 4 are neither by this reckoning. Three were wrong when they were kept (S1330, S2099, S2320); the fourth, S1309, was read before the
page asked of every 0 whether there had been an occasion (S2400, 2026-12-28T12:55Z). S1311 and S1339 were read before it too. So **medium's kept verdicts
were no safe answer key**: they called a miss that was none in at least 3 of 40.

## How far to trust it

- One reader worked the cases by hand, and knew both answers. Medium's second reading, begun after most of those rulings, agreed with each made for low; S2688 was settled with its help.
- A case where all three readings agree was not worked by hand: a fault they share would not show.
- These pages hold 6 figures of 4 to 6 past changes; a live page holds up to 16. In the live runs at medium a figure cost 10.6 k (66 runs, 910 figures), and
  18.0 k on pages of 8 figures or fewer, against 25.5 k here at medium. The ratio of the two efforts is what carries over, not the price.
- Two readers at low said that they had come upon an earlier reading in `watchdog.jsonl`, of S2320 and S2351. Both answered otherwise than it did.

## Again

From the root of a tree: `python3 cases.py <dir> <key file elsewhere>`, `trial.sh <dir> low`, `trial.sh <dir> medium`, `python3 compare.py <dir> <key> low medium`,
each by its path here. The cases are drawn from the looks kept by then, so a later draw is another sixty. `live.py <from>` prints the price of the live runs.
