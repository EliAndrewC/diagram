# Whether the archives' indexes should stay checked in (S1519, 2026-12-26)

S1519 asked that `archive/INDEX.md` and `archive/index.json` of a feature be made when wanted, not checked in, because many hand-in
conflicts name them; or that the reason they must be checked in be said.

## The answer

**They stay checked in. No hand-in ever stopped because of them, and the work that made them conflict has moved elsewhere.**

| | 11-26 to 12-24T12Z | 12-24T12Z to 12-25T17Z (the task's window) | 12-25T17Z to 12-26T06:30Z |
|---|---|---|---|
| hand-in conflicts | 642 | 184 | 85 |
| of them naming an index | 17 | 23, of 12 tasks (`INDEX.md` 23, `index.json` 20) | 0 |
| stopped by an index | 0 | 0 | 0 |
| naming an index, every blocker another archive file | 7 | 16 | 0 |

- **The hand-in settles them by itself.** All 43 index paths of the window are logged `its rule would resolve it; left with the rest`: the
  rules resolve all of a hand-in's conflicts or none, so an index is left only where another file stops it. The archive's merge rule
  writes both indexes again from the two sides.
- **What did stop those 23.** In 16, the numbered part files alone (`archive/plan-done/N-T-T.md`, `archive/tasks-done/N-T-T.md`) and flat
  `tasks-done.md`, added or deleted by one side. In the other 7, a review ledger, a process ident's files or source files.
- **What they cost.** From a task's first such conflict to its hand-in: 89.5 minutes for the 12 tasks, 1.1 to 23.6 each. That is the
  whole stop, whose cause is the other files, so it bounds the indexes' cost from above; by the count their own share is none.
- **Why they stopped.** The last such conflict was at 12-25T08:24Z. At 16:07Z that day 498 T13 made each open task a file of its own, and
  the features whose ticks still wrote archives closed. No conflict since names an index, over 249 hand-ins. An old plan section
  still goes to an archive when its task is ticked, as three did on 12-25 and 12-26; few are left.
- **Why made ones would be no better.** The numbered parts would conflict just as they do, so none of the 23 would have gone. A tool also
  reads the index at a revision (`git show`), and a task longer than a part is cut into pieces that carry no heading, so which tasks a
  part holds is not always in the part.

## How it was counted

`sh count.sh <the git directory>/builder-pool.log <since> <until>` reads the `hand-in-conflict` lines; its output is `count.txt`. The
minutes are from the log's `utc` of a task's first conflict naming an index to the first `done` line of the same tree after its last.
The 249 hand-ins are the `done` lines with `handed_in` true in the last span.

**Not counted**: a conflict the hand-in settled with nothing left over writes no line on that log, so how many there were is not known.
They stopped nobody.
