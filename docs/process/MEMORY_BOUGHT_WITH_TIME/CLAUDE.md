Where many sessions share one machine, renders, tests and heavy record commands give up time to use less memory

- `slower_is_fine`: a render or a test run made somewhat slower to hold less memory is a good trade, and is made on purpose.
- `width_measured`: how many run at once is set by measuring memory against time. A picture renders at most three tiles at a time
  (`TILE_WORKERS`, 3, measured: a render's peak fell from about 970 to 540 MB, and its time rose from 2.2 to 3.2 s).
- `record_takes_turns`: the record's heavy commands, those measured past about 150 MB (a GUESS), run at most `record-places` at once on
  the machine (`make tiers`; 3, a GUESS). One past the count waits, before it reads anything, and says who holds the places. The wait
  has no end, but a landing's ends at 900 s (a GUESS): the command then runs with no place, and says so.
- `undoing_put_to_gm`: a trade is not undone to win the time back until the GM has seen what memory it would cost, from the table in
  `docs/guidance/engine/performance/part-1.md`.

No tool refuses a wider setting, so there is no escape; the comment at each setting says that it is deliberate.
