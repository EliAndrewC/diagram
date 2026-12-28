# The trial of the question lists (S1092, 2026-12-28)

Question: which questions of the lists earn their place, by the notes that the first tasks wrote beside their answers, and what does a list cost?

**Answer.** All ten Hook questions stay: each changed what was done at least once in six tasks. Of the eleven Measurement questions two changed
nothing, 7 (is a number a guess) and 10 (is everything asked answered). No question of either list goes deeper and finds nothing often enough to
matter. Writing a list's answers takes 400 to 1,900 output tokens; the looks behind them were not measured.

The bars were set before the trial (`../../../history/01.md`, 2026-12-22): a question settled one way in every task that changes nothing goes, and one that
goes deeper and finds nothing in at least 5 tasks gets a stricter line. "In every task" is read here only from 9 notes up (a GUESS).

## The two lists

| list | tasks | notes | cheap look settled it | changed what was done | went deeper, changed nothing |
|---|---|---|---|---|---|
| Hook | 6 | 57 | 39 (68%) | 25 (44%) | 1 |
| Measurement | 12 | 103 | 91 (88%) | 22 (21%) | 5 |

In each cell of the next table: answers that changed something, of all noted; then how many the cheap look settled.

| question | Hook | Measurement |
|---|---|---|
| 1 | 2 of 6; 3 | 1 of 12; 10 |
| 2 | 3 of 6; 5 | 5 of 11; 10 |
| 3 | 2 of 5; 5 | 4 of 12; 10 |
| 4 | 4 of 6; 2 | 5 of 12; 12 |
| 5 | 3 of 6; 4 | 3 of 11; 8 |
| 6 | 1 of 6; 5 | 2 of 3; 2 |
| 7 | 1 of 5; 5 | **0 of 9**; 9 |
| 8 | 3 of 5; 3 | 1 of 9; 7 |
| 9 | 3 of 6; 4 | 1 of 11; 10 |
| 10 | 3 of 6; 3 | **0 of 12**; 12 |
| 11 | - | 0 of 1; 1 |

- **Hook 4**, what it costs on an ordinary day, did the most: 4 of 6, each time by going deeper.
- **Going deeper pays**: of the 18 Hook answers that did, 17 changed the work; of the 12 Measurement ones, 7.
- **Measurement 7** has a tool already: `make decide` refuses a figure with no label in a plan section (`PLAN_LINTED_BEFORE_REVIEW.figures_labeled`), though
  not in a results file or a small change. Its answers are 191 bytes at the median.
- **Measurement 10** holds the filing checklist's items since S1104, and stands with 1 and 4 in place of a plan review, so it cannot simply go.

## The other lists, whose tasks wrote the same notes

598 more notes. One question passes the bar for a stricter line: **Speed-up 8**, did the whole get faster, went deeper and changed nothing in
8 of 17. Seven of the 8 waited for something that exists only once the change is on `develop`; one (S1847) timed it and could not show the gain.
Its page has been reworded since, but not for that case.

Never changed anything, all settled by the cheap look: Speed-up 2, 6 and 9 (17 notes each), Lane 3 (16), 1, 9 and 10 (15 each), Move 1 (14). Rows with fewer
than 9 notes are in `counts.tsv` and decide nothing.

## The two lighter ways

- **A quick count** (questions 1, 3, 4, 10): 11 done, every one with its four answers, 878 bytes at the median. One carries notes, S920: question 4
  changed what was done, the others nothing, 2 minutes and 2,000 tokens by its own guess.
- **A small change to a hook** (question 1 and those it touches): 4 done (S2055, S2056, S2060, S2064), 11 open. None carries a note, so whether the
  way is enough is **not settled**. No one of the 4 added a question to those its filing named. Since S1839 and S1912 most small changes answer no list
  but the aim's, so few will come.

## What a list costs

| list | tasks | output tokens to write the answers, median (range) | the builders' own guesses |
|---|---|---|---|
| Hook | 6 | 1,355 (1,100 to 1,936) | 2 to 25 minutes, 2,500 to 60,000 tokens |
| Measurement | 12 | 849 (417 to 1,462) | 1 to 10 minutes, 1,500 to 15,000 tokens |

- Writing took 0.1 to 0.2 minutes a list, which the task waits on. The figure is the list's share, by characters, of the replies that wrote it (`cost.tsv`).
- The guesses count the looks too, and the work the looks led to. All 18 are guesses, and no log tells a look made for a question from the work itself,
  so the whole cost of a list is **not measured**.
- The replies that wrote answers read 158,698 to 954,928 tokens of context a list; they wrote the rest of the section too.

## Which tasks were read

31 tasks were filed with a place for notes and the Hook or the Measurement list. 18 are filled in, landed 2026-12-25 and 12-26 by New York time, and every one was read;
none carries both lists. Left out: 10 still open, 2 withdrawn (S143, S136), and S1704, done with its notes empty. So the twenty the trial asked
for were 18.

## What it does not show

- Whether a note is true: each is the builder's own word on its own work, and no reviewer judged it.
- That a question catches nothing: with 0 of 12 its true rate may be as high as 22 in 100, with 0 of 9 as high as 28 (95%).
  `make question-misses`, read 2026-12-28, names none of the ten questions above as one that should have caught a correction by the GM.
- How the lists do now: `measurements.md` got its question 11 during the trial, and several pages were reworded after it.

## What was decided

No page is changed here. Filed: S2678, the ten questions that never changed anything, each dropped, kept or made a tool's check; S2680, the line of Speed-up 8; S2681, the
notes asked no more, 407 empty places standing in open tasks and 109 in closed ones.

## Method

From the repository root, `<here>` this directory:

- `python3 -I <here>/count.py .` gives `counts.tsv`; with a list's name after it, each note and answer. `light.py .` gives `light.tsv`; `price.py .`, `price.tsv`.
- `cost.py . <file>` gives `cost.tsv`, the file naming the transcripts: `grep -rlF "changed what was done: " ~/.claude/projects --include=*.jsonl`, 490 of them, 1.1 GB. The search
  took 108 s and the reading 54 s at a load of 45 to 55.
