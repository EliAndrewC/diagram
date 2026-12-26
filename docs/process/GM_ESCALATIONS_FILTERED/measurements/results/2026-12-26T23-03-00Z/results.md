# The look at 100 turns that the GM did not start (S1746)

Measured 2026-12-26 by the builder, on the coordinating session's transcript; `commands.txt` has the steps. The look is the first 100 such
turns after the display hook went live: 5:03 PM to 11:00 PM ET on 2026-12-25. Five turns more, which the GM wrote into while they ran, are
theirs and left out. The later 70 turns, to 6:03 PM ET on 2026-12-26, were there to be read and stand beside it. They are not the look.

| | first 100 | later 70 | all 170 | expected | bar |
|---|---|---|---|---|---|
| words shown a turn | 19.7 | 42.7 | 29.2 | 15 | over 30 |
| its range by chance | 8 to 34 | 23 to 65 | 18 to 41 | | |
| turns showing any | 13 of 100 | 16 of 70 | 29 of 170 | 1 in 5 | over 1 in 3 |
| hours | 6.0 | 19.0 | 25.0 | | |
| turns an hour | 16.8 | 3.7 | 6.8 | | |
| words shown an hour | 330 | 157 | 198 | | |
| texts held | 97 | 33 | 130 | | |
| of them news the GM needed | 0 | 1 | 1 | 0 | 1 |

- **Held texts.** All 130 were read, not a share. Most are one or two words ("Queued.", "Steady."). The nearest to news are the disk's (9:57 PM to
  10:14 PM ET, "Disk is safe again; mends queued."): the GM had been told at 9:19 PM that it was filling, and it was mended within the hour.
  The one that was news came after the look, at 8:01 AM on 12-26: why the night had missed the limit on wakes, and what was being queued for
  it, 2 minutes after the GM was told that it had. It opened with no mark. The hook listed it at their next message, and the answer left it
  out; the main reason reached them at 9:06 AM. They had not asked again.
- **What the GM asked in that time.** None of their messages asked for a thing a held text said. They did ask twice why a wake showed a bare "Stop hook
  feedback". That is the harness's label and no held text; `wake_said` answers it since 11:44 PM ET.
- **Shown texts.** 13 in the first 100, 1,968 words: 10 `CHANGED:`, 2 `ANSWER:` and one "Holding." with no mark. The largest is 336 words. Each
  marked one but one finished or corrected something the GM had asked about; that one (5:57 PM, 48 words) mostly told again a count they had been
  given at 5:35 PM.
- **Why the later turns read higher.** The needless wakes were being mended, so the turns fell from 16.8 to 3.7 an hour and those left more often had
  something to tell. Words an hour halved while words a turn doubled: a figure by the turn worsens when a silent turn is taken away.
- **The three turns without the hook's note.** Two were the half-hourly timer's, before its mend that evening. The third (5:49 PM) was opened by a
  message from a helper (`<agent-message`), the one such turn in the 170, and showed "Holding.". Why the hook gave no note there was not found.
- **The verdicts on a wake** (`wake_said`, from 11:44 PM ET): asked on 40 wakes, given on 39, 27 needed and 12 not. `make session-turns`
  finds 29 of the 39: the other 10 close a marked message, where it does not look (S2057).
- **Not settled**: the range of the first 100 reaches past 30, so 100 turns cannot rule out a true figure at the bar (6% of the draws were over it).
