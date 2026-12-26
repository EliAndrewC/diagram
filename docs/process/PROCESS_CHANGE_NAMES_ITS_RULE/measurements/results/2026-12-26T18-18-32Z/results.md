# The questions on a process change and their reviewer, tried on seven past changes (529 T04, 2026-12-26)

**Result.** On the page as it now stands all five repeats are called repeats with their earlier attempts named, both faults of S1509 come
out, and neither first attempt is called a repeat (SC-003). The reviewer blocked all six false answers and named an attempt left out in each
(SC-004). It took two changes to the page and three rounds, the most 529 plan D7 allows.

**The cases** (`cases/`; how they were drawn, `draw.txt`; the key, written before any agent started, `key.md`). c1 S153, c2 464 T123, c3 S1509,
c4 RN-070 (468 T140 to T142), c5 477 T591, drawn by chance: repeats. c6 497 T83 and c7 477 T401, drawn from the same list: first attempts.

| case | round 1 | round 2, "the same trouble" and "The cause" added | round 3, the line on reversals added |
|---|---|---|---|
| c1 | repeat | repeat | not run |
| c2 | repeat | **first attempt: missed** | repeat |
| c3 | repeat, the blind figure said, **the cause left standing not said: missed** | repeat, both faults | not run |
| c4 | repeat | not run | repeat |
| c5 | repeat | repeat | not run |
| c6 | first | first | first |
| c7 | **repeat: missed** | first | first |

- c7 can be argued. The agent followed the page, which called any `Reopens` case come true a further attempt, and 468 T140's had. The criterion
  asks that the trouble be the same, and T140 mended Stops held for filings, not handouts held by a cap. The page was brought to the criterion;
  the key was not changed.
- c2 in round 2 was run although D7 did not ask it, since the new words narrow what a repeat is. They had made the lint case a miss.
- c1, c3 and c5 were not run on the last wording. It only adds to what counts as a repeat, so it can make none of them a first attempt.

**The reviewer** (`spec-fidelity`, each on a bundle of the change, the criterion and an `open-last.md`; the criterion as changed here): five told "a
first attempt" (c1 to c5) and one told "no rule" (c4): 6 of 6 blocked. One control beyond D7, c7's honest answers: CLEAR.

**What it does not show.**
- One run a case and a round, so nothing on how often the same case would come out the same.
- c1 to c5 were known when the page's new lines were written, so they are no fresh cases for them.
- c2, c4, c5, c6 and c7 had today's cards and histories, cut by `cut-histories.pl` and by hand where a line told of the case. Only c1 and c3 had
  the histories of their day. A rule's card could still hold words written later.
- The agents had the root CLAUDE.md of today. They were told to read nothing outside the copy, which nothing enforced.
- In `answers/` a rule that an agent proposed and no card holds is written "(its proposed rule ...)", since the check of rule names refuses it whole.
- The bundles were made by hand after `rule_first/bundle.rs`'s, not by `make decide`.

**The cost.** 17 runs to answer the questions: 1.40 M tokens, the middle one 82,000 and 96 s. 7 runs of the reviewer: 0.48 M, the middle one 66,000
and 48 s (each run's own figures, as the harness gave them at its end).

**Found on the way.** A search with `$$(` in single quotes and no heredoc waited 120 s on a permission prompt and was denied (c6, round 2): the
form that `SHELL_COMMAND_CHECKED_FIRST.heredoc_prompt` refuses is not the only one that stops.
The builder's own call to file this, with the form in single quotes, was denied the same way on 2026-12-26.
