The status line shows the job line last made while a new one is made beside it, so it never drops out

- `kept_line_shown`: a redraw prints the line kept in the lane's `segment.txt` and does no other work.
- `refresh_beside`: where that line is older than `FRESH` (10 s, a GUESS), a refresh starts on its own, and the next redraw shows what
  it made. One refresh runs at a time.
- `stale_not_shown`: a line older than `STALE` (120 s, a GUESS) is never shown.
- `waits_when_empty`: with no line fit to show, a redraw waits up to `WAIT` (200 ms, a GUESS) for the refresh.
- `blank_logged`: a redraw that shows nothing writes the cause to `segment-blank.log` beside the kept line.

Nothing is refused, so there is no escape.
