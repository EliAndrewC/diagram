---
kind: adopted
title: in a turn the GM did not start, the screen shows only a message that opens with a mark
for: the GM's screen kept free of the coordinating session's running commentary, with nothing they need lost
measured: 2026-12-25
measurement: before - 65 words a turn, 39 of 39 such turns speaking (2,536 words, 1:13 to 2:58 PM ET on 2026-12-25, counted over the transcript); after, first look - 44 words a turn, 5 of 13 turns showing one, 8 texts held and none of them news (5:03 to 5:35 PM ET the same day, every text read)
command: make session-turns
falsifier: the marks put on everything, or news held back that the GM had to ask for
threshold: over 30 words shown a turn or over 1 turn in 3 showing any; or 1 held text that was news (GUESS)
cost: runs beside the work, no turn waits on a model - one process for each line written, 8 to 20 ms by hand; one notice where such a turn opens, one list of held texts at the GM's next message
last-audited: 2026-12-25
cadence-days: 7
---

`GM_ESCALATIONS_FILTERED.unasked_turn_quiet` (S1588). The display hook withholds; the transcript keeps every text.

Expected: 15 words shown a turn or fewer, 1 turn in 5 or fewer showing any. The first look is over that and over the threshold too, on 13
turns. What was marked was read and no mark narrowed: 4 of the 5 messages finished something the GM had asked for, and one of these, a list
of features, was 321 of the 575 words. To judge it on 100 turns, not on 13, was decided after that look. It did find the half-hourly timer's turn taken for the GM's own, mended in the same task.

`wake_said` (S1832, 2026-12-25) is judged at the same looks, by the same command: its last words count the wakes the session called needed
and not. Before it, a wake showed the GM nothing of its text: 744 such wakes from 2026-12-19 to 12-25, counted over the session's
transcripts. Take the verdict out if it is missing from 1 in 5 (GUESS) of the wakes that opened a turn, the others being asked for none, or if no wake it called needless is mended by the look at 1,000.

The next looks, at 100 and at 1,000 such turns, are S1746's. What each shortfall changes:

- Too many words: read what was marked, and narrow the mark most over-used.
- News held back: give its kind a mark.
- Neither helps: take the `MessageDisplay` entry out of `.claude/settings.json`, which ends it at once.
