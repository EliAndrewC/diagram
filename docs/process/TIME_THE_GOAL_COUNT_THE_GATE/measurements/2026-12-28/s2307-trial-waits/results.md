How long builders waited on timed trials of their own (S2307), read on 2026-12-28 from the builders' transcripts.

- `python3 -I trial-waits.py <from> <to>` gives the figures: `day.txt` is 2026-12-27T06:20Z to 12-28T06:20Z, `week.txt` the seven days to the same hour.
  A task's name after the two times lists its waits.
- Counted: every builder session begun in the time, 222 and 2,555. Waits open at once are joined. Waits under a minute in all are left out.
- **Day**: 7 sessions, 89.9 minutes; S2265 (37.2) and S2237 (33.8) hold 79% of it.
- **Week**: 56 sessions, 322.8 minutes, 2.2% of the sessions. Seven waited over 10 minutes and hold 168.0; held to 10 each they would have waited 98.0 less.
- **Too high**: a wait is known by the name of the script or file. Of the five tasks whose waits were read (S2237, S2265, S2264, S1729, S1975), S1975's were
  in part the runs of the hook suites it was sent to time, and one of its rows overlaps other work.
- **Too low**: a trial under another name is not seen, nor the slowing of the other builders.
- **What asked for them**: question 8 of `docs/process/question-lists/speed-ups.md`, "Any other change is timed", for every speed-up of ten code lines or more.
  `measurements.md` asks for no trial; its question 2 says to do one run first and multiply.
