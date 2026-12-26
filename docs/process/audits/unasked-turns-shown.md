---
kind: adopted
title: in a turn the GM did not start, the screen shows only a message that opens with a mark
for: the GM's screen kept free of the coordinating session's running commentary, with nothing they need lost
measured: 2026-12-26
measurement: the look at 100 turns, 2026-12-26 - 19.7 words a turn, 13 of 100 showing one, 97 texts held and none of them news (docs/process/GM_ESCALATIONS_FILTERED/measurements/results/2026-12-26T23-03-00Z/results.md); before - 65 words a turn, 39 of 39 such turns speaking (2,536 words, 1:13 to 2:58 PM ET on 2026-12-25, counted over the transcript); after, first look - 44 words a turn, 5 of 13 turns showing one, 8 texts held and none of them news (5:03 to 5:35 PM ET the same day, every text read)
command: make session-turns
falsifier: the marks put on everything, or news held back that the GM had to ask for
threshold: over 30 words shown a turn or over 1 turn in 3 showing any; or 1 held text that was news (GUESS)
cost: runs beside the work, no turn waits on a model - one process for each line written, 8 to 20 ms by hand; one notice where such a turn opens, one list of held texts at the GM's next message
last-audited: 2026-12-26
cadence-days: 7
---

`GM_ESCALATIONS_FILTERED.unasked_turn_quiet` (S1588). The display hook withholds; the transcript keeps every text.

Expected: 15 words shown a turn or fewer, 1 turn in 5 or fewer showing any. The first look is over that and over the threshold too, on 13
turns. What was marked was read and no mark narrowed: 4 of the 5 messages finished something the GM had asked for, and one of these, a list
of features, was 321 of the 575 words. To judge it on 100 turns, not on 13, was decided after that look. It did find the half-hourly timer's turn taken for the GM's own, mended in the same task.

THE LOOK AT 100 TURNS (S1746, 2026-12-26): kept, and no mark narrowed. Neither bar is crossed. Of what was expected, the turns showing any are
within 1 in 5, and the words, 19.7 a turn, miss 15. What was marked was read: all but one of the marked messages finished or corrected something
the GM had asked about, so no mark is over-used.

Two things seen in the 70 turns after it are for the look at 1,000:

- They read 42.7 words a turn, over the bar, while the words shown an hour fell from 330 to 157. Needless wakes had been taken away, and a figure
  by the turn worsens when a silent turn goes. So that look reads the words an hour beside it. The bar itself is not moved.
- One held text was news: why the night missed the limit on wakes. One is the bar. Its kind has a
  mark already and the session used none, so the step below for held news does not mend it; the answer after it left it out too.

`wake_said` (S1832, 2026-12-25) is judged at the same looks, by the same command: its last words count the wakes the session called needed
and not. Before it, a wake showed the GM nothing of its text: 744 such wakes from 2026-12-19 to 12-25, counted over the session's
transcripts. Take the verdict out if it is missing from 1 in 5 (GUESS) of the wakes that opened a turn, the others being asked for none, or if no wake it called needless is mended by the look at 1,000.

At the look at 100 its verdict was given on 39 of the 40 wakes asked for one, so it stays. `make session-turns` found 29 of them; since S2057 it finds a
verdict on any line.

The next look, at 1,000 such turns, is S2058's, about 2027-01-08. What each shortfall changes:

- Too many words: read what was marked, and narrow the mark most over-used.
- News held back: give its kind a mark.
- Neither helps: take the `MessageDisplay` entry out of `.claude/settings.json`, which ends it at once.
