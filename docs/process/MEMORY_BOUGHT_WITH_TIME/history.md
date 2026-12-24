## Fast, or fit to share (2026-09-07)

- **Weighed**: a full run made as fast as one session could have it, against one that several sessions can run side by side.
- **Taken**: `slower_is_fine`. The GM asked for both a short run and no overload: `specs/503-top-level-tidy/rulings-2026-09-07.md`. How
  long the run may take is `TARGET_TIME_RATCHETED`'s.
- **Reopens**: the sessions moved to machines of their own.

## Three tiles at once (2026-10-04, 324)

- **Weighed**: every tile at once, against a cap.
- **Taken**: `width_measured` and `undoing_put_to_gm`. The GM accepted the slower render:
  `specs/503-top-level-tidy/rulings-2026-10-04.md`.
- **Rejected**: the count chosen at launch from the machine's load, which changes too fast to be read once.
- **Reopens**: a render's peak that no longer rises with the tiles at once.

## A table in the engine's guide, or a decision (2026-12-23, 503 T43)

- **Weighed**: the trades left in a table, against a decision the settings cite.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: the memory limit raised well past what the sessions use together.
- **Measurements**: the setting as it stands
  - `2026-12-23T17-31-51Z`: `TILE_WORKERS` is 3, as first measured (324)

## The record's heavy commands, all at once or in turn (2026-12-23, 511 T04 and T93; placed 2026-12-24, 524 T63)

- **Weighed**: how check bundles started together are kept from filling the memory. On 2026-12-23 seven, of 208 to 228 MB each, started
  within a minute, and three processes were killed (`docs/process/audits/record-places.md`).
- **Weighed**: which decision owns it: this one, `MEASURED_MAX_BUILDERS`, `WAIT_BOUNDED_BY_PRODUCER` and `RECORD_CHECKS_OWED_BY_WORDS`.
- **Taken**: `record_takes_turns`, here: the same rule, time given up for memory, at another place.
- **Rejected**: a `make` put on the research sessions' PATH, the stopgap of 2026-12-22: it held only the calls whose session's PATH named
  it, and said nothing of the wait.
- **Rejected**: `MEASURED_MAX_BUILDERS`: it sets how many builders work at once, by what lands; the record's commands are no builders.
- **Rejected**: `WAIT_BOUNDED_BY_PRODUCER`: it bounds a session's shell loops, by whether their writer lives.
- **Rejected**: `RECORD_CHECKS_OWED_BY_WORDS`: which checks are owed does not change with how many run at once.
- **Reopens**: a process killed for memory while the places are held, or a landing's wait that reaches its end.
