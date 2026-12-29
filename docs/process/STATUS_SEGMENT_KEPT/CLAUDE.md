The status line never drops out, and calls a held tree empty only where nothing fills or holds it

- `kept_line_shown`: a redraw prints the line kept in the lane's `segment.txt`, starts no program it waits for, and does no other work.
- `refresh_beside`: where that line is older than `FRESH` (10 s, a GUESS), a refresh starts on its own, and the next redraw shows what
  it made. One refresh runs at a time.
- `stale_not_shown`: a line older than `STALE` (120 s, a GUESS) is never shown.
- `waits_when_empty`: with no line fit to show, a redraw waits up to `WAIT` (200 ms, a GUESS) for the refresh.
- `blank_logged`: a redraw that shows nothing writes the cause to `segment-blank.log` beside the kept line.
- `asking_not_empty`: a held tree whose builder ended with a question for the session is never shown as empty. Once the question has
  stood unanswered for `STATUS_ASKING_S` (15 minutes, a GUESS) the line names the tree as `waiting for an answer`; until then it
  leaves it out. `empty` is a tree that could work and that nothing fills or holds.
- `answered_waits`: a tree reads as `waiting for an answer` only while one is owed. Once a handoff of its task is written after its builder
  ended, or where the builder's report names the time or the landing it waits for, it reads as `waiting`.
- `empty_says_why`: a tree the line would call empty is named by its task, with why nobody works on it: `no builder: S2839 in b7 (its builder
  stopped unfinished)`.

Nothing is refused, so there is no escape.
