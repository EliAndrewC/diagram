# A builder's turns counted by a target (S2220), 2026-12-27

`make builder-turns SINCE=<ISO UTC>` prints the table S2211 made by hand (`../s2211-builder-turns/results.md`). It counts the fix builders
that began since then and took 15 turns or more. Its figures agree with S2211's scripts where both count the same sessions.

Run at 2026-12-28T02:48Z with `SINCE=2026-12-26T17:00:00Z`, and over the five sessions begun after S2211, S2210 and S2212 had landed
(`SINCE=2026-12-28T02:30:00Z`). Those five were still at work, so only their first and two of the refusal rows can be read, and five are few.

| a builder, at the mean | 29 small tasks | all 355 | the 5 begun after |
|---|---:|---:|---:|
| reading before the first edit or check | 7.66 | 7.86 | 4.00 |
| work to the first make decide | 5.59 | 10.85 | |
| the first make decide to the last hand-in | 11.76 | 12.55 | |
| the last hand-in and after it | 2.90 | 3.26 | |
| all its turns | 27.90 | 34.51 | |
| calls the read bar refused | 1.79 | 2.59 | |
| openings cut at 30,000 characters | 1.00 | 1.01 | 0.20 |
| calls refused for a guard file written from the shell | 0.45 | 0.38 | 0.40 |
| calls any guard refused | 2.90 | 3.92 | |

What the turns were, read in the same transcripts:

- **Before the first edit**: in the small tasks read turn by turn, the opening read again and the calls the read bar refused, which S2211
  changed; the rest is reading the code the task names. Nothing further is taken out here.
- **After the hand-in**: of 24 small tasks with one, all took exactly two turns more, the report and the last message. The report now goes in
  the hand-in's own command.
- **A guard file from the shell**: 143 refusals; 85 were followed by the same command with the comment added. The changed guard, asked the
  144 refused commands of a run minutes later, passes 97 and refuses 47 (of the small tasks' 11: 5 and 6).
  Most of the 47 write the Makefile or one of its pieces.

A transcript also keeps copies of its messages, in records of type `api-request-blob`; a count that reads them doubles the refusals.
