# Promotion's waits for a compiler place, two days after S1716 (S1721, 2026-12-27)

Read 2026-12-28 about 01:40Z. The waits by `../../2026-12-25/standalone-s1716-critical-places/day.py <from> <to>`, from the `slot-wait`
`Phase` lines; the second reading by `marks.py <from> <to>` beside this, from the slots' own marks. S1716 was committed 2026-12-25T22:16Z.

| window (UTC) | the check tree's waits | minutes | its build lines | refreshes, minutes | all other trees' waits, minutes |
|---|---|---|---|---|---|
| 12-24 21:16 to 12-25 21:36 (before) | 90 | 83.0 | 2,446 | 89, 469 | 1,158, 3,246 |
| 12-26 01:00 to 12-27 01:00 | 0 | 0 | 3,391 | 138, 350.5 | 1,599, 1,510 |
| 12-27 01:00 to 12-28 01:00 | 0 | 0 | 1,661 | 36, 66.1 | 185, 107.5 |

- The zero is no lost line. The check tree logged its builds on both days, other trees' waits were logged in the same files, and the marks
  agree: from 12-27T10:49Z on, 572 of its builds got a first place within 0.1 s each, where the window before had 92 of 241 past 1 s.
- Between S1716's commit and 12-26 01:00Z the check tree waited three times, 349, 1 and 36 s, the last at 12-25 22:54Z. Which tools
  those runs had was not looked at.
- Place 1 was lent 44 times from 12-27T10:49Z on, 5 of them while a build of the check tree ran. None made it wait.
- The refreshes did not grow longer: a mean of 2.5 minutes on 12-26 against 5.3 before.

What differs between the days: the count of places went from 8 to 10 at 12-26 05:00Z, and promotion has taken libraries from the shared
compile cache since 12-26 17:07Z (S1947). 12-27 was a quiet day. 12-26 is the fair test: other trees still waited 1,510 minutes, and
the check tree not once, its first four hours at 8 places included. How much of the fall each change made was not parted.

Not known: how often place 1 was lent on 12-26. The marks from 12-26T01:16Z to 12-27T10:49Z are gone from both `holds` files.

Left out: `check-develop`, promotion's second tree since the evening of 12-27, which stands in line as an ordinary build. It waited twice, 0.4 minutes in all.
