# Why a rule's reviewer opens histories before the bundle's own entries (S2688, 2026-12-28)

**The search it was given prints lines without their entries.** All 14 reviews that read a history before `open-last.md` did so after a grep.
What they opened is mostly not in that file.

    runs.py 2026-12-28T17:09:00 2026-12-28T23:59:00 runs.jsonl      # s2568-after/, run at about 22:00Z
    reads.py runs.jsonl replay

| who | first rounds | read a history before `open-last.md` | only after it | lines read before | of them in `open-last.md` | greps printed, middle KB |
|---|---|---|---|---|---|---|
| `rule-check`, Sonnet | 20 | 11 | 8 | 2,238 | 266 (12%) | 91 |
| `rule-check`, Opus | 5 | 3 | 1 | 1,676 | 0 | 72 |
| a plan with its rule, Opus | 12 | 0 | 6 | 0 | 0 | 113 |

- **S2568's 31 of 36 is too high as a count of the order passed over.** Its pattern takes `cat histories/commit.md`, a one-line file, for a history, and
  counts reads after `open-last.md`, which the MANIFEST allows for an entry that file lacks.
- **The greps print more than the histories opened**, for Sonnet 1.7 to 2.1 MB against 0.55 MB over the 20 runs.

## The same words asked of `make rule-history WORDS=`

For the 20 runs on Sonnet, all the `-e` and `-E` words of a run's greps before `open-last.md`, in one call:

| | the greps | the search |
|---|---|---|
| printed, middle KB | 84 | 21 |
| of the 77 attempts named in the 20 verdicts, found | 41, anywhere in a line | 43, under a heading |

## What this does not show

- Whether reviewers will use it: no review has run with the new MANIFEST yet. The `looks` trigger of S2688 reads that.
- The other 34 of the 77 were found by `rule-history RULE=`, by a grep whose words the script does not read, or in `open-last.md`.
- A saving in tokens is a GUESS: 63 KB less is some 16 k tokens of a run, at Sonnet's rate, if nothing else is read in its place.
