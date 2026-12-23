Where many sessions share one machine, some render and test time is given up to use less memory

- `slower_is_fine`: a render or a test run made somewhat slower to hold less memory is a good trade, and is made on purpose.
- `width_measured`: how many run at once is set by measuring memory against time. A picture renders at most three tiles at a time
  (`TILE_WORKERS`, 3, measured: a render's peak fell from about 970 to 540 MB, and its time rose from 2.2 to 3.2 s).
- `undoing_put_to_gm`: a trade is not undone to win the time back until the GM has seen what memory it would cost, from the table in
  `docs/guidance/engine/performance/part-1.md`.

No tool refuses a wider setting, so there is no escape; the comment at each setting says that it is deliberate.
