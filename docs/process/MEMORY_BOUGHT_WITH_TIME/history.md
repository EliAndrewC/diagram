## The table of trades comes here (2026-12-26, 503 T66)

- **Weighed**: the table left in the engine's guide, which is going, against in this decision's reasons.
- **Taken**: here, where `undoing_put_to_gm` sends its reader. The trades that went with the Python engine are left out: the stitch's child, the
  maps drawn at once after a landing, and the test workers.
- **Reopens**: the figures measured again on today's renderer.

## Fast, or fit to share (2026-09-07)

- **Weighed**: a full run made as fast as one session could have it, against one that several sessions can run side by side.
- **Taken**: `slower_is_fine`. The GM asked for both a short run and no overload: `specs/503-top-level-tidy/rulings-2026-09-07.md`.
- **Reopens**: the sessions moved to machines of their own.

## Three tiles at once (2026-10-04, 324)

- **Weighed**: every tile at once, against a cap.
- **Taken**: `width_measured` and `undoing_put_to_gm`. The GM accepted the slower render:
  `specs/503-top-level-tidy/rulings-2026-10-04.md`.
- **Rejected**: the count chosen at launch from the machine's load, which changes too fast to be read once.
- **Rejected**: a finer grid of tiles (2026-10-05, 326): it saved 10 to 20 MB more, and each one broke the bound of 3.81 s on a render, 324's
  mean of 3.41 s and 0.4 s more (`specs/326-tile-clip/spec.md`, SC-002).
- **Reopens**: a render's peak that no longer rises with the tiles at once.

## A table in the engine's guide, or a decision (2026-12-23, 503 T43)

- **Weighed**: the trades left in a table, against a decision the settings cite.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Rejected**: the table alone: a ruling kept outside the process decisions is a second way of tracking what was decided, by whom and why
  (the same request, about 10:45 AM). The table stays, for its figures.
- **Reopens**: the memory limit raised well past what the sessions use together.
- **Measurements**: the setting as it stands
  - `2026-12-23T17-31-51Z`: `TILE_WORKERS` is 3, as first measured (324)

## The record's heavy commands, all at once or in turn (2026-12-23, 511 T04 and T93; placed 2026-12-24, 524 T63)

- **Weighed**: how check bundles started together are kept from filling the memory. On 2026-12-23 seven, of 208 to 228 MB each, started
  within a minute, and three processes were killed (`docs/process/audits/record-places.md`).
- **Weighed**: which decision owns it: this one, `MEASURED_MAX_BUILDERS`, `WAIT_BOUNDED_BY_PRODUCER` and `RECORD_CHECKS_OWED_BY_WORDS`.
- **Weighed**: a wait with no end for every caller, against one that ends for a landing.
- **Taken**: `record_takes_turns`, here: the same rule, time given up for memory, at another place.
- **Taken**: a landing's wait ends at 900 s, a GUESS (`docs/process/audits/record-places.md`); `why.md` has the reason, under
  `record_takes_turns`.
- **Rejected**: a `make` put on the research sessions' PATH, the stopgap of 2026-12-22: it held only the calls whose session's PATH named
  it, and said nothing of the wait.
- **Rejected**: `MEASURED_MAX_BUILDERS`: it sets how many builders work at once, by what lands; the record's commands are no builders.
- **Rejected**: `WAIT_BOUNDED_BY_PRODUCER`: it bounds a session's shell loops, by whether their writer lives.
- **Rejected**: `RECORD_CHECKS_OWED_BY_WORDS`: which checks are owed does not change with how many run at once.
- **Reopens**: a process killed for memory while the places are held, or a landing's wait that reaches its end.

## One search model for the machine (2026-12-22, 501 T97 and 502 T27; placed 2026-12-25, 528 T59)

- **Weighed**: a model for each search, one search at a time behind a lock, or one model that answers every search. A model held 1.13 GB
  for a question and 1.34 GB for a batch of 8 passages, and the guard on memory killed a copy on 2026-12-21 and on 2026-12-22.
- **Weighed**: which decision owns it: this one, `MEASURED_MAX_BUILDERS`, `COMPILER_PLACES_SHARED`, or an ident of its own.
- **Taken**: `search_model_one`, here: time given up for memory, as `record_takes_turns` does. The count of 1 is the GM's
  (`specs/501-lane-builder-followups-8/request.md`, "2026-12-22: several research sessions at once, the archive search one at a time").
- **Rejected**: the lock round the whole search: one search held it for 1,260 s while its tree waited to compile, and no other tree could
  search.
- **Rejected**: `MEASURED_MAX_BUILDERS`: it counts builders, by what lands. `COMPILER_PLACES_SHARED`: it rations compilers, and would stand
  unchanged with two models.
- **Reopens**: the model's memory falls under what one of the record's heavy commands holds.

## Tools that wait give their freed memory back (2026-12-22, 502 T26; placed 2026-12-25, 528 T59)

- **Weighed**: freed memory left with the tool that waits, against given back first. Over 40 s on 2026-12-22 our own tools held about 2.4
  of the 7.6 GiB in use, most of them waiting; a test run's parent held 318 MB with 13 MB of it live.
- **Taken**: `waiting_gives_memory_back`, here: a little time at each wait for memory the others need.
- **Rejected**: `MEASURED_MAX_BUILDERS` as its owner: the count could stay as it is with or without this.
- **Reopens**: the looks at a program's start are measured to cost more than a hundredth of a landed task's time, over the last 50 (a GUESS).

## The search's model waits for room in memory (2026-12-26, S1305)

- **Weighed**: a further attempt after 501 T97 and 502 T27, not enough because the rule was too loose: it counts the models and never asks what
  is free. The one model loaded whatever is free, against a wait for room.
- **Taken**: `search_model_room`, here. In the samples of 2026-12-22 to 26 there was no room 23% of the time: half of those spells were over in
  32 s and nine in ten in 3 minutes, the longest lasting 6.3 h, in the night of the 22nd. Of ten of the 15 kills
  looked at, five had no room before the load.
- **Rejected**: 4,096 MiB, which would have been short 35% of the time.
- **Rejected**: the free memory as the landing's test workers read it, which counts the file cache as in use.
- **Reopens**: the guard on memory kills the server again, more than once in a week (a GUESS).

## A place is unlocked by name when it is let go (2026-12-26, S1609)

- **Weighed**: a further attempt after 463 T104, 464 T22 and 477 T403, not enough because other: each had one taker wait until the lock
  was free, and the lock still outlived its holder. A child another thread is starting has a copy of the lock's open file until its
  exec, and the lock lasts as long as any copy. With children starting beside it, 290 of 3,000 places let go read as held at the next look.
- **Taken**: `l7r_os::tool::Held`, which unlocks for every copy when it is dropped, for the places of `record_takes_turns` and the backup
  push's lock. None of 3,000 then read as held.
- **Rejected**: the test loosened to allow more looks: the wait on a place no one holds is real, a second at each look.
- **Reopens**: a place no command holds is read as held.
