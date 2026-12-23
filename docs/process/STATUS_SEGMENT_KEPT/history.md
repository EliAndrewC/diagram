## Made at each redraw, or kept and refreshed (2026-12-06, 470 T162)

- **Weighed**: the line made inside the redraw, against the last one shown while a new one is made.
- **Taken**: `kept_line_shown`, `refresh_beside`, `stale_not_shown` and `waits_when_empty`. The GM reported the gaps:
  `specs/503-top-level-tidy/rulings-2026-12-06.md`. Making the line had taken 92 to 429 ms at a moderate load, and 26 redraws had run
  past the limit in 13 minutes.
- **Rejected**: a program that stays running and refreshes every few seconds: it would use the processor whether or not anyone is
  looking.
- **Reopens**: the GM reading a line as wrong that a refresh had already put right.

## A gap with no cause given (2026-12-06, 470 T169)

- **Weighed**: gaps known only by the status program's own log, against a line that says why.
- **Taken**: `blank_logged`.
- **Reopens**: a gap whose cause the log does not tell.

## A mechanism with an audit entry, or a decision (2026-12-23, 503 T43)

- **Weighed**: the audit entry alone, against a decision the code cites.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: the timeouts still counted below, whose cause has not been looked for.
- **Measurements**: the redraws that still run out of time
  - `2026-12-23T17-31-51Z`: 1,220 since 2026-12-17, 423 of them on 2026-12-22, so the gaps have not ended
