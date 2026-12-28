# Later rounds of spec reviews that found nothing with a harm (S2646, 2026-12-28)

**The answer.** Of 113 later rounds read (2026-12-17 to 28), 82 found nothing with a harm, 73%: 68 were FAITHFUL and 14 asked only for
changes that would have harmed nobody. A harm mark would have ended 16 of 154 rounds before they ran (10%), and all 16 of those were
FAITHFUL, so nothing would have been lost. They are short: a mean of 34 s against a median of 133 s for any round, 9 minutes of reviewer
time in 12 days. So the mark pays where it is words on the two reviewers' pages alone, and not as a record with its second look as plan
reviews have (S2633).

## Counts

| rounds of spec reviews, 2026-12-17 to 28 | rounds | FAITHFUL | CHANGES REQUIRED with a harm | with none |
|---|---|---|---|---|
| a spec's first reading | 41 | 16 | 23 | 2 |
| every later round | 113 | 68 | 31 | 14 |
| all | 154 | 84 | 54 | 16 |

Of the 45 later rounds that asked for changes, 14 named no harm (31%); of the 25 first readings, 2 (8%).

The 30 days asked for reach back to 2026-11-28. Before 2026-12-17 the agents' replies are gone, and the review ledger holds a verdict and a
line: 109 later rounds with a verdict (MODE 3, and MODE 2 of a spec read before), 64 FAITHFUL and 45 CHANGES REQUIRED, harm not judged; 10 more
later rows state no verdict there. Over the 30 days, then, at least 132 of 222 later rounds (59%) found nothing with a harm.

## How it was found

- Rounds since 2026-12-17: the transcripts under `~/.claude/projects` of `spec-fidelity` and `spec-fidelity-verify` whose dispatch names MODE 2
  or MODE 3; 156 read 2026-12-28, less one copy and one aborted run. A later round is every MODE 3 dispatch, and a MODE 2 reading of a feature
  read before. The verdict is the last `FAITHFUL` or `CHANGES REQUIRED` of the reply (two replies opening with their verdict: by that).
- Harm, by S2633's two kinds, one reader's judgment of each CHANGES REQUIRED reply's items: a harm where at least one item, built as written,
  would do something wrong to someone (a GM ask dropped, work lost or held, a wrong fact recorded); none where every item mends the text.
- Earlier rounds: the rows of `.tooling/logs/review-ledger/2026-1[12]*.md` of `spec-fidelity` with MODE 2 or 3, one a (subject, wall, tokens).
- A round a mark would have ended: the next round of the same feature after a CHANGES REQUIRED that named no harm.

Each round, its verdict and its harm: `rounds.tsv` beside this (the transcripts are kept about 12 days, so the command cannot be run again later).

## Limits

The reviewers named no harm themselves: the split is one reader's, as S2633's was. A reviewer told to name harms may name one more freely.
The 16 count rounds and not the drafter's mending, which stays.
