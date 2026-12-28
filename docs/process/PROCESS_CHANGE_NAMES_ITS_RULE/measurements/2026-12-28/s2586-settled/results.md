# Blocks for answers: what they asked, and what S2117 had settled (S2586, 2026-12-28)

**The answer.** Of 10 blocked plan reviews that S2583 read and that refused an answer S2117 does not settle, 2 would now be settled with no second
review, 5 more changed only words and still go to a reviewer, and the 3 that changed the work or its figure all go to one.

## How it was found

The 26 blocked plan reviews that S2583 read (`readings.tsv` there says what each changed), joined to the refused decisions kept in
`l7r-plan-reviews/`. 15 refused only attempts, numbered questions of a list, or the rule named. 5 of these were for attempts and nothing else (S1948,
S1455, S2081, S2220, and S2312, which changed the work): S2117 rules those already, so they are not counted here. Each other verdict's `why` was
read against the form: does it ask for something to be built or decided, for a figure the work reports or rests on, for another rule, or for a look?

| what the block changed | the form says: the answer alone | the form says: asks more |
|---|---|---|
| words alone, 7 | S2103, S1267 round 2 | S1536 and 532 T01 (a rule), S2099 round 2 (a test to write), S2366 round 2 (a line of the section and one of `ident.json`), S1950 (a page to rewrite, and what becomes of S1486) |
| the work or its figure, 3 | none | S1877, S2311, S2056 |

**A wording turned down.** The form first said `true` wherever anything must be measured. That sent S1267 to a reviewer too, which asked only for the figure
by which the change would later be judged, and caught 1 of 7.

**Under a third, and kept so.** To catch the other five the tool would have to pass a new rule, a test, or a page or line outside the lists, each of
which is work and no answer. The 7 verdicts were written with nobody asked to tell the two apart, so what they lump together a reviewer may now
split. The looks take the share in use.

**Counted twice.** A first count had 4 of 7; the plan review of 2026-12-28 read S2366 and S1950 again and was right.

**What it does not hold.** One reader's judgment, on few cases. No reviewer has yet been asked by the form, and one that says `false` too freely
would let the last row through. The look S2586 set reads ten settled ones.

## What S2117 had settled, and what is left

`count.py 2026-12-28`, run at 18:23Z: 98 blocked verdicts, 47 of them by their ids for answers alone, 14 of those for attempts and nothing else. 12
said that nothing more was asked, all for attempts; 4 of the 12 were judged by a reviewer again all the same. The tool settled 10, none with
an answer changed. S2583 counted 54 of 95 for answers: it took a refused rule, and an id in other words, for one too.

**What it may save**: 33 of 98 blocks are for other answers. Were later rounds spread evenly over the blocks, that is 8.8 M of price a day of the
26.0 M they take, and some 2.5 M at the share above (2 of 7).
