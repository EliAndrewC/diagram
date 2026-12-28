How long builders waited on replays over past cases, and whom the line at 10 minutes would have stopped (S2453), read on 2026-12-28 from the
builders' transcripts.

- `python3 -I replay-minutes.py <from> <to> [<task>]`, run from a tree, gives the figures. `day.txt`: sessions begun 2026-12-27T06:20Z to 12-28T14:30Z.
- 394 sessions: 262 newly held to their replays, 89 speed-ups held to trials and replays, 43 held to neither (a measurement, or no task file found).
- **Newly held**: 8 waited a minute or more on a replay, 79.6 minutes in all. Refused at 10 minutes: 2, S2086 with 19.4 of 31.3 minutes still to come, S2091 with 15.4 of
  27.2. Both were read, and each was a wait on a replay. S2091 was still at work when this was read.
- **Speed-ups**: 4 refused. S2237 and S2412 waited on trials in the background, which S2365's guard did not count.
- **S2086's replay**: 535 cases, for each two `git archive`, a `tar` and a start of each program judged, four cases at once, at a load above the cores. 154 cases were
  judged at 12:20Z, 357 at 12:23Z and all by 12:26Z, from 12:17Z.
- **S2056's trial** ran as a temporary test by `make rust-test` and is not counted: its wait was the compiling and one command on which the guard never ended (S2396).
- Limits: a replay under another name, one run as a test (S2459), and a wait on a pid written as a bare number are not seen. A wait made beside other calls is counted whole.
