# 494 T01: the memory gate retired - the "after" figures

Read 2026-12-25 04:49Z, read-only, by 477 T631's own script, `../../2026-12-16/477-t631-memory-gate/before.py` (its output here is
`after.txt`), against its `before.txt`. The retirement reached `staging` at 2026-12-17 00:45Z; the pool log's last memory refusal is
00:43:37Z that day. After is the seven whole UTC days 12-18 to 12-24, before the seven 12-10 to 12-16; 12-17, the day of the change,
and the part day 12-25 are in neither.

## The answer

Throughput went up 2.7 times, no handout has been refused on memory since, and memguard killed little for four days, then much more from
12-22 on. The rise began five days after the retirement, so the retirement alone does not explain it; nor does the builder count (below).
Nothing here asks for the line back: with it refusing, memguard killed 7 times on 12-16.

| | before, 12-10 to 12-16 | after, 12-18 to 12-24 |
|---|---|---|
| hand-ins (a day) | 427 (61) | 1,139 (163) |
| of them from light trees, which compile nothing | 0 | 429 |
| from the building trees alone (a day) | 427 (61) | 710 (101) |
| takes | 605 | 1,451 |
| refused on memory | 105 | 0 |
| refused on the count | 56 | 2,581 |
| memguard kills | 8 | 37 |
| kills per 100 takes | 1.3 | 2.5 |

| day | takes | hand-ins (light) | count refused | tasks refused on the count | memguard kills |
|---|---|---|---|---|---|
| 12-17 | 91 | 59 (0) | 18 | 9 | 2 on file, 3 known |
| 12-18 | 106 | 77 (0) | 7 | 5 | 0 |
| 12-19 | 172 | 123 (0) | 23 | 6 | 1 |
| 12-20 | 170 | 152 (18) | 146 | 65 | 1 |
| 12-21 | 249 | 156 (13) | 1,541 | 163 | 1 |
| 12-22 | 167 | 113 (72) | 656 | 119 | 11 |
| 12-23 | 275 | 225 (162) | 195 | 30 | 10 |
| 12-24 | 312 | 293 (164) | 13 | 11 | 13 |

## What the figures say

- **Memguard kills.** 12-18 to 12-21: 3 kills over 697 takes (0.4 per 100). 12-22 to 12-24: 34 over 754 (4.5 per 100). The 37 fall in 28
  bursts (kills under 5 minutes apart are one). What was killed: `l7r-gate` 9, a whole command 9, the archive's `l7r-embed` 8, `rustc` 4,
  `python3` 4, `l7r-rust`, `script` and `grep` 1 each.
- **The builder count does not explain the rise by itself.** The setting's commits (`git log --grep='tiers builders='`, their commit times)
  against the 34 kills of 12-22 to 12-24 are in the table below. At a count of 6 there were 0.34 kills an hour, where 12-18 to 12-21,
  mostly at 6 too, had 3 in 96 hours, 0.03 an hour.

  | count set | hours | kills | kills an hour |
  |---|---|---|---|
  | 4 or 5 | 8.3 | 4 | 0.48 |
  | 6 | 20.8 | 7 | 0.34 |
  | 7 | 5.6 | 2 | 0.36 |
  | 8 | 25.8 | 14 | 0.54 |
  | 9 | 11.6 | 7 | 0.60 |

- **Memguard also acted at less.** To 12-22 it acted at 9.0 GB or more in use under a 10 GB cap, from 12:18Z on 12-23 at 8.0 to 8.9 GB,
  so part of the rise may be its own rule: not measured.
- **The cap's stalls.** Every one of the 2,581 refusals found at least as many trees held as the count allows: none was a free place
  refused. The figure counts asks, not lost work: the same task is asked for again and again, so 12-21's 1,541 are 163 tasks. How long
  work waited on them was not measured. They fell to 13 on 12-24, the day with the most takes.

## Limits

- Cause is not shown. Between the two windows the compile slots and tokens, light trees, the run list's runner and the builder count
  all changed too, and from 12-23 a start asks the memory in use first (511 T23). Hand-ins differ in size as well.
- memwatch's notices before 12-17 10:03Z are gone from its folder, so the before kills are `before.txt`'s and cannot be read again. A
  kill at about 02:50Z on 12-17 is known only from a commit's words (aa1ed2d5ba).
- 477 T631's record says it was read at about 18:50Z on 12-16, but `before.txt`'s row for that day equals the whole day's as read now (17
  of its takes came after 18:50Z), so that day is taken as whole.

## How the added columns were read

    L="$(git rev-parse --path-format=absolute --git-common-dir)/builder-pool.log"
    # light hand-ins by day
    jq -Rrc 'fromjson?|select(.event=="done" and .handed_in and (.tree|test("/light")))|.utc[0:10]' "$L" | sort | uniq -c
    # tasks refused on the count by day; add .held and .builders for the held-against-count check
    jq -Rrc 'fromjson?|select(.event=="count-refused")|[.utc[0:10],.detail]|@tsv' "$L" | sort -u | cut -f1 | uniq -c
    # each kill's time and process
    cd ~/.claude/memwatch/events; for f in $(grep -l 'memguard killed' *.txt); do date -u -r $f +%FT%H:%MZ; grep -o 'memguard killed .\{0,60\}' $f; done
