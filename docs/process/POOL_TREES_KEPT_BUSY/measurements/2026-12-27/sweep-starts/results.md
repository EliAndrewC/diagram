# Four starts at once, or as many as there are trees, on the runner's own sweeps (S2222, 2026-12-27)

**What was read.** Each `run-dispatch` move of `.git/l7r-lane/lane.jsonl` from 2026-12-25T20:00Z, when S1550's bound of four had landed, to
2026-12-28T03:47Z, a stopped builder's resume left out, since the ends' sweep makes those one after another and never met the bound.
Moves of one `utc` are one sweep. A start is under way from its `take` line in `.git/builder-pool.log` to the time in its `agent_log`'s
name. Where a start kept its tree, and so has no `take`, it is counted from the sweep's own beginning, which can only overstate.

| | |
|---|---|
| sweeps with a start | 522 |
| starts | 749 (22 with no take of their own) |
| sweeps of four starts or more | 12, the largest 23 |
| most starts under way at once | 2, in 51 sweeps; 1 in the other 471 |
| from a tree taken to its builder launched | median 12 s, 90% within 26 s, longest 134 s |
| from a tree taken to the next one taken | median 14 s, 90% within 111 s |

**What it says.** The bound of four never held a start back: the picks go one at a time, each waiting for the last one's tree, and a start
is over about as soon as the next one's tree is held. So four and twelve would have been the same run, and no trial of the two on the
runner was made.

**What stops a sweep first.** Room in memory is asked at each pick for the next start and all under way, 2,560 MiB each (`start-room-mib`),
under the container's limit of 10,240 MiB. A fourth beside three asks the whole limit, so with anything in use the memory refuses it
before a bound of four could. The sweeps ended for want of memory 9 times in the same window (`run-places` moves).

**Not measured**: more than two starts of a sweep under way at once, which has not happened.
