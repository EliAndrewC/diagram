# Which of four doubted builder steps earn their time (S2274, 2026-12-28)

Question: what does each of the four steps of `make builder-checks` that a reader refused cost, and what does it save?

**Answer.** The spec lint and the comment form save no builder anything and go. The format earns its time. The question whether a change is
of comments alone is needed only where a crate is named.

| step | minutes, 24 to 28 December | red runs | verdict |
|---|---|---|---|
| spec lint | 69.9 | 3, in 3 tasks | to validation |
| comment form | 47.9 | 21, in 2 tasks | to validation |
| comments alone? | 10.3 on the 28th, 4.4 of them with no `CRATE=` | none can be | with `CRATE=` alone |
| format | 5.0 on the 28th by the clock | 39 on the 28th | kept |

The 39 red runs, let through, would have waited for a build slot (186.8 minutes over 671 runs that day, 17 s each) and compiled (a red
build took 9.0 s at the median): about 17 minutes.

## Method

`steps.py` sums each step's `Phase` lines of the event log; `runs.py` groups them by run, and takes the format's time from a run's first
such line to its last, since crates are formatted side by side. Both were run on 2026-12-28 at about 14:50Z, so that day is not whole; the
files `steps.txt` and `runs.txt` are of a run some minutes later.

## What it does not show

- That each format red would have failed to compile: the log keeps no text of them. S2256's reader found most of those it could read to be
  files that did not parse or were missing. The 17 minutes are so a ceiling.
- What a slot wait costs under another load: the mean is of one day.
