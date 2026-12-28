How long measurements waited on runs of their own tools (S2522), read on 2026-12-28 from the builders' transcripts.

- `python3 -I own-tool-minutes.py <from> <to> [<task>]`, run from a tree, gives the figures. `day.txt`: sessions begun 2026-12-25T00:00Z to 12-28T21:30Z, a task's
  sessions added together, speed-ups left out.
- 84 measurements: 13 waited over 10 minutes. S2455 waited 39.0 of its 94 minutes, in 26 calls.
- The calls of S2455, S2456, S1978, S1877, S1602 and S2582 of 10 s or more were read. S2582's 34 minutes were model runs it was asked to make, no tool over past data, so it is not
  among the five tried.
- What each run took is from the tasks' own files and reports; how the new words did on seven of them is in `docs/process/question-lists/measurements-tried.md`.
- Limits: a call is known by its words, so a heredoc that edits a file counts where the machine was slow, and a wait made beside other work in one call is counted whole.
  Not every one of the 13 was read: S128, S2292, S2326, S1956, S1048, S2296 and S2584 are as the program gives them.
