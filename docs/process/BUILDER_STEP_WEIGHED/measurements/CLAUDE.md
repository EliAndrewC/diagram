- `make builder-steps-cost DAY=<date>`: each step, its minutes over every builder that day, the minutes its row states and the
  gigabyte-minutes its trees held.
- Its limits: a step inside another is counted in both, so the lines do not sum; a span is put to the day it ended in; memory is sampled every
  ten seconds, so a shorter step shows little or none; and a step that writes no line to the log is not there.
- `make <command>` lines are the calls builders made of the other commands their brief and files name, a builder being a session that
  called `builder-checks` or `builder-done` that day; one that called neither is missed, and a session that held several trees shows no
  memory for them.
