An estimate in hours of the work left lists the pieces that remain

- `hour_range_held`: a session's turn does not end on a final message that gives a range of hours for work left (`6 to 12 hours from done`,
  `6-12h remaining`) and lists no remaining pieces. Instead: list them, each step of the plan that no task covers yet among them.
- `remaining_pieces_listed`: the list that answers it is two items or more, under the estimate itself or under a lead-in that names what
  remains (`What remains:`, `Steps left:`). A list of anything else, such as the work done today, does not.
- `time_left_only`: a range on a line that names no work left, or that says time was spent (`took`, `lasted`), is no estimate. A single
  figure, and a range of days or weeks, are not read.

The final message alone is read, its quoted words and code left out. A builder's or another agent's message is not read, nor that of a
session the lane's runner or another session started.

**Escape**: a line of the final message starting `ESTIMATE_OK: <reason>`, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks,
for a range that is not of work left, or where the GM asked for the range alone. It passes `hour_range_held` for that message, and is
logged; with no reason it is refused.
