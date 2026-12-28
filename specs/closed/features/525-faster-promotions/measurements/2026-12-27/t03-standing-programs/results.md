# How long a test program that stands built waited for promotion's compiling (525 T03, 2026-12-27)

Load this file when: you ask why promotion tests what stands built before its first build, or what those asks cost.

`python3 -I standing.py /diagram/.worktrees/check < <the event log>` (its output in `standing.txt`): promotion's runs from 2026-12-25T00:03Z to
2026-12-27T23:23Z, read from the end of `l7r-events/_unassigned.jsonl`. A crate stands built where the run's first `slot-tell` line for it is of code 2.
The runs are told apart by their `kept-read` line or a gap of ten minutes, so two close runs may count as one.

- 93 of 346 runs compiled something and had a crate that stood built, 3 such crates at the median.
- The first test of such a crate began 1.7 minutes after the first compile began at the median, 2.8 at the mean, and over a minute after it in 59 of the 93.
- Asking all of a run's standing crates took 1.3 s at the median, 5.4 in the slowest tenth and 49.5 at the most. It was over half a minute in 1 of the 93.

So the asks go before the first build, as plan D5 has it, and not between two builds.

How long a wrong table was told sooner is not measured here: no promotion has run the new order yet.
