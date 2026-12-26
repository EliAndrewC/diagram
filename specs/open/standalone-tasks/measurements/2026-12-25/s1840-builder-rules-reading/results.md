# What reading the builder rules costs a small change (S1840, 2026-12-25)

S1840 proposed one short page in place of the builder rule files, on two medians of S1831: 30,786 characters of rules read, and 2.8 minutes
to the first edit. S1831 did not measure how much of those minutes the reading takes. This does.

**Method.** `first.py` reads the transcripts of the 41 builders of hand-ins under ten code lines that made a code edit it can see, from
the list S1831's `hand_ins.py` wrote. The time runs from a builder's first line to the end of its first code edit, so it is a little longer than
S1831's 2.8 minutes, which stop where the edit is asked for. Each turn (the model writing, then its tools running) counts whole as one kind;
a turn that reads a rule file beside anything else is counted as reading rules, so that figure is the most it can be.

| part of the time to the first edit | median seconds | sum over the 41 |
|---|---|---|
| all of it | 228 | - |
| turns that read a rule file | 9 (p90 22, most 100) | 562 |
| turns on the task's own papers (its section, git's log, process documents) | 39 | 2,981 |
| turns reading the code, and tests or scripts run | 59 | 4,831 |

- The turn after a rule read took 10 s at the median. Were all of it thinking about the rules, the reading would cost 19 s.
- A turn before the first edit took 14 s at the median.
- The rules were 7.5% of a builder's input tokens up to its hand-in at the median, p90 11.5%, at 3.6 characters a token (GUESS), over a
  median of 26 model calls.
- `tools.py` lists the longest calls. Plain reads that seem to take 120 s stood in one batch with a test run or a script, and waited for it: no stall.

**What it means.** A page of no length at all would save about 9 s a change, some 4.5 minutes over 30 changes a day (the task's GUESS of 30),
against the 2 minutes a change and 60 minutes a day it was filed with. One more refusal met for want of a rule costs a turn, 14 s, and takes that back.

**Limits.** A first edit is found by pattern; one made by a script written to `/tmp` is found late, so the 228 s is the most it can be.
What the rules make a builder do later (its section, its answers, its report) is not counted here: S1839 holds that.
