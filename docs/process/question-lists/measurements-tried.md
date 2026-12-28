# The measurement list tried on five past cases

Load this file when: you change a question of [measurements.md](measurements.md), or ask what the list has been seen to catch. Whoever
answers the list need not read it. It was moved here from that page on 2026-12-27 (S2116), its words unchanged.

This was done on paper, from the records. All five are figures that were wrong or said the wrong thing. The first two were named in the
task, and question 3 was partly written from the second, which proves little. The other three were chosen because no question was
written from them, and each went wrong in a different way.

| Case | What went wrong | Caught by |
|---|---|---|
| **The "lint" row that was compiling** (2026-12-19) | The GM was told builders had spent 214 minutes on "Lint and format". He asked about lint in the builders. It was nearly all a check that other code still compiles. | **3**, but only if it is asked of the message to him |
| **The "compiles" that were not all of them** (451 T522) | A report showed 19 compiles and 28 test runs for one task. Two kinds of compile were missing from the 19. | **3** |
| **The reviewers who seemed too harsh** (479 T13) | Three reviewers looked much too harsh. Each time a dispute ended with the work accepted, it was counted as the reviewer being wrong. Of 8 read in full, 7 had said the reviewer was right. | **3** |
| **The wait that was always there** (494 T89) | A report's largest wait was 5,760 minutes. That is 8 builders' trees waiting for every minute of 12 hours. It counted minutes when nothing was waiting. | **5** |
| **The date that moved** (472 T24) | A tool's starting point was called exact, and its count came within 0.1% of an earlier one. The start was a date with no time, which was read as a different moment depending on when the tool was run. | **none** |

What the trial shows:

- **Four of the five were caught, but only two of the three that count.**
- **The lint row went wrong after the measuring was over.** The agent that measured it had called the row "lint, format, cargo
  check". The session shortened that when it passed the figure on. It was never a task, so a list attached to tasks would not have
  been asked. So question 3 is now asked of such a message as well.
- **The harsh reviewers** were found before anyone acted on them, by reading the 8. Question 3 asks for that reading when a result
  is a surprise, as this one was.
- **The moving date shows a gap.** Nothing here asks whether the tool itself is right, and close agreement looked like proof. It did
  little harm: the count moved by about 0.1%. But the reviewer who found it had counted again his own way, and put the tool as much
  as 11% out. That did not hold up either. Question 9 now asks for a small case whose answer is known, which might have caught it.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long ten answers take. That needs real use.

**Does the cheap look still catch them?** Each case was gone through again on paper on 2026-12-21, with the two lines each question now
has. The answer is the same four. The cheap look catches the lint row, if it is asked of the message, and the missing compiles. It also
shows the wait at the very most it could be, which sends question 5 deeper. The harsh reviewers need the deeper reading of ten.
