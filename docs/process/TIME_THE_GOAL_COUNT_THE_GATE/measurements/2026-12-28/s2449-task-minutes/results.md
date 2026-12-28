How long the builders of each task waited on trials, on builds made for them, on callgrind and on replays, and whom the line at 10 minutes would have
stopped once a task's builders are taken together (S2449), read on 2026-12-28 from the builders' transcripts.

- `python3 -I task-minutes.py <from> <to> [<task>]`, run from a tree, gives the figures; with a task it prints each call. `day.txt`: sessions begun
  2026-12-27T06:20Z to 12-28T16:00Z.
- 415 sessions of 344 tasks: 66 tasks held to trials (a speed-up), 239 to replays and callgrind, 39 to neither (a measurement, or no task file found).
- **The three tasks complained of**: S2373 34.7 minutes, 34.6 of them its two builds at `opt-level = 3`, 24.0 still to come at the refusal; S2348 65.4
  over two builders, 53.3 to come; S2391 17.3 of callgrind, 6.1 to come.
- **All**: 13 of the 305 tasks held would be refused a call, with 223.9 minutes after the first refusal.
- **Read for a refusal of correct work**: a first form counted S2298's own test runs, since the call that took an `opt-level` out of the manifest reads like one
  that puts it in, and S2345's scripts that write its plan section and show a timed command there. Both are told apart now and have a test.
- Limits: a build at another setting by the environment or in a second copy of the tree, a test that times itself in an ordinary build (S2459), and a wait
  on a pid written as a bare number are not seen. A script is read as it stands now, not as it stood at the call.
