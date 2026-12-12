# 483 T31: process-format's new ground on the pilot, run by run

Measured 2026-12-12 by 483 T31's builder, from the four process-format runs on `COORDINATOR_ONLY_ORCHESTRATES` (spec US8 scenario
6, FR-033, plan D17). The question (the GM, 2026-12-12, 483 T31's line): after the first round or two, how much new ground was the
reviewer finding? The stopping rule written from these figures is `docs/process/process-format.md`, "The stopping rule".

## The runs

| run | verdict | bundle (`/diagram/.git/l7r-process-format/`) | after | findings |
|---|---|---|---|---|
| 1 | `verdict-1.md` | `20261212T052330Z` | - | 13 |
| 2 | `verdict-2.md` | `20261212T053751Z` | 483 T22's fixes | 16 |
| 3 | `verdict-3.md` | `20261212T055225Z` | 483 T23's fixes | 5 |
| 4 | `verdict-4.md` | `20261212T060047Z` | 483 T24's fixes | 10 |

The verdicts are the session's copies (never ledger rows), copied here unchanged. A finding is a BROKEN entry: each BROKEN line and
each numbered item under one; run 2's `no_duplication` item 11, "counted with 4", is part of item 4, and its items 1 to 10 are
findings 7 to 16 here. Run 1's header says 12; its entries are 13. 44 in all. The bundle `20261211T121357Z` is not the pilot's
(D17).

## Method

Each finding's row in `findings.tsv` carries its quoted WORDS: a fixed string copied from the verdict's quotation, cut to a span
that stands verbatim in the finding's own bundle (three of run 2's quotations dropped backticks the file holds; they were put
back). The file is the one the words stand in (run 2's finding 8 names why.md's `edit_permit` and quotes history.md's words;
history.md is searched). Each bundle's section for that file (from its `### docs/process/COORDINATOR_ONLY_ORCHESTRATES/<file>`
heading to the next such heading) was joined to one line, runs of whitespace collapsed to one space (the bundles wrap at about 130
columns), and searched for the words as a fixed string (bash `[[ $section == *"$words"* ]]`), first in the finding's own bundle
(all 44 found) and then in each earlier run's bundle. `seen` records each earlier bundle's answer: `words` (found), `file` (the
file there, the words not), `nofile` (no such file).

The class, by D17's order, the first that fits:

1. `old-text` - the words in the same file of an earlier bundle: text an earlier run read and did not flag;
2. `fix-introduced` - the file in an earlier bundle, the words in none: text a fix wrote;
3. `new-file` - the file in no earlier bundle;
4. `finer-reading` - the words overlapping an earlier finding a fix answered, judged by hand.

Every finding of runs 2 to 4 names a file, so one of the first three always fits, and by that order class 4 is never the class
taken. The hand judgment is kept in its own column, `also`: a finding whose paragraph or sentence an earlier finding named and a
fix answered (and run 2's finding 7, whose history.md half run 1's finding 2's fix wrote). Run 1 has no earlier bundle and is
classed `first-run`, the baseline the classes are counted against.

## The counts

| run | findings | old-text | fix-introduced | new-file | finer-reading (class) | `also`, a hand note |
|---|---|---|---|---|---|---|
| 1 | 13 | - | - | - | - | - |
| 2 | 16 | 15 | 1 | 0 | 0 | 3 |
| 3 | 5 | 4 | 1 | 0 | 0 | 2 |
| 4 | 10 | 8 | 2 | 0 | 0 | 6 |
| 2-4 | 31 | 27 | 4 | 0 | 0 | 11 |

- New ground after run 1 was 4 findings of 31 (13%), each on text the round before had written: run 2's `git_discards` card line
  (from run 1's `behavior_named` fix), run 3's 477 T309 history entry (written by 483 T23) and run 4's two history bullets 483
  T24 rewrote. No finding fell on a file new to its bundle: `measurements/quiz/questions.md` entered at run 3, which flagged
  nothing in it.
- 27 of 31 (87%) fell on text an earlier run had read whole: 15 of run 2's 16 stood word for word in run 1's bundle (among them
  the `carries` entry with no Taken bullet, unchanged since run 1); run 4's three GM quotations in `questions.md` stood in run
  3's bundle, which reported none of them.
- The counts did not fall run by run (13, 16, 5, 10): each run reported a share of what stood, and the next reported more of the
  same text. By hand, 10 of the 31 are finer readings: each sits in a paragraph or sentence an earlier finding named and a fix
  answered (the 11th hand note is run 2's finding 7, half on text a fix wrote).
- The standards changed once in the four bundles: 483 T23 added `no_duplication`'s split between why.md and history.md before run
  3 (the bundles' standards sections differ there alone). 5 of runs 3 and 4's 15 findings are `no_duplication`.
- Cost: run 3 about 45k input and 3k output tokens, run 4 about 47k and 3k (the agent's own report, verdicts 3 and 4); runs 1 and
  2 reported none.

## Under the stopping rule

The rule `docs/process/process-format.md` now holds, applied to these runs: run 3's 1 fix-introduced finding fixed, its 4 old-text
findings put to the round arbiter, and run 4 not run. Run 4's 10 findings would have gone unreported, its three GM quotations among
them, a breach of FR-015 that a later edit's run or the roll-out's wave would meet: the cost the rule accepts against a fourth run
of about 50k tokens whose findings were 8 in 10 on text already read.
