Where many sessions share one machine, renders, tests, record commands and searches give up time to use less memory

- `slower_is_fine`: a render or a test run made somewhat slower to hold less memory is a good trade, and is made on purpose.
- `width_measured`: how many tiles a render draws at once is set by measuring memory against time: at most three (`TILE_WORKERS`, 3,
  measured on the earlier renderer: a render's peak fell from about 970 to 540 MB, and its time rose from 2.2 to 3.2 s).
- `record_takes_turns`: the record's heavy commands, those measured past about 150 MB (a GUESS), run at most `record-places` at once on
  the machine (`make tiers`; 3, a GUESS). One past the count waits, before it reads anything, and says who holds the places. The wait
  has no end, but a landing's ends at 900 s (a GUESS): the command then runs with no place, and says so.
- `search_model_one`: the archive's search model is in memory at most `embed-places` times at once on the machine (`make tiers`; 1, the
  GM's). One server holds it and answers every tree's searches in turn, so any number of research sessions may search. A server past
  the count loads nothing, waits with no end and says who holds the place.
- `search_model_room`: that server loads the model only where 3,420 MiB are free under the memory limit, the file cache not counted, and
  every process stood waiting for memory at most 10% of the last minute (a GUESS). Until then it waits with no end, and says why at the
  start and each minute.
- `waiting_gives_memory_back`: a tool of ours gives its freed memory back to the machine before it waits on a compiler, a place, a model's answer
  or its own next look, and as it starts another program, where it holds 32 MiB or more and 16 MiB or more is there to give (each a GUESS).
- `undoing_put_to_gm`: a trade is not undone to win the time back until the GM has seen what memory it would cost, from the table in this
  decision's `why.md`.

No tool refuses a wider setting, so there is no escape; the comment at each setting says that it is deliberate.
