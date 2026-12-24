## A turn that ends quietly, or one held until the feature is set down (2026-10-18, 385 T70)

- **Weighed**: a check every ten minutes, a guard at each Stop, and a turn that ends on a question as a second way out.
- **Taken**: `open_work_told` and `read_error_passes`, by a guard at the Stop, since a check on a timer would only sample what a Stop sees
  every time (385 T70, D89, D90). The GM asked for the check in 385 amendment 8.
- **Rejected**: the question as a way out: the plan review showed that it passes the quiet turn the guard exists for.
- **Reopens**: a set-down given for a wait on the GM in more than 10 of the last 50 landed tasks (a GUESS).

## Launches and notices as two sets, or in order (2026-11-21, 451 T65)

- **Weighed**: launched and notified ids held as two sets; an interim notice that never ends anything; the agent's own transcript asked.
- **Taken**: `running_read_in_order`, with the agent's transcript asked after an interim notice.
- **Rejected**: the two sets, which read a builder resumed by a message as finished.
- **Rejected**: an interim notice that never ends anything: 8 of the 58 agents that gave one never notified again, and would have run for
  good.
- **Reopens**: a running agent read as finished, or an ended one that keeps the check silent.

## A task that waits, named as the next (2026-11-21, 451 T102)

- **Weighed**: every open task as a candidate, against a clause on its line that says what it waits on.
- **Taken**: `waiting_unnamed`. The Stop had named tasks that waited on a measured day or night.
- **Rejected**: a bare date as a wait: it would hide a task with no landing behind it and no reason recorded.
- **Reopens**: a waiting task named as the next, or one hidden whose wait was met.

## The same block again and again (2026-11-23, 451 T171)

- **Weighed**: the block in full at each Stop, against once while its words are unchanged.
- **Taken**: `said_once`: most of the repeats told the session nothing new. A compaction, a clear or a resume forgets what was said.
- **Reopens**: a session that lost the block by another way than those three and was not told again.

## A block at the Stop, or a check once idle (2026-11-23, 451 T183)

- **Weighed**: the block at each Stop, a cron, a notification hook, and a background Stop hook that can wake the session.
- **Taken**: `idle_check_says`, `active_silent` and `held_unnamed`. The GM proposed the shape and approved it (451 request.md, 2026-11-23).
  Replayed on that day's Stops, the session's 69 blocks came to 4, none of them this decision's.
- **Taken**: an unchanged block is not repeated even as one line, `said_once`.
- **Rejected**: the block at the Stop: it fired while the session rightly waited, and under rulings that held new work.
- **Rejected**: a cron, which always submits a prompt, and a notification hook, which cannot reach the session.
- **Reopens**: a builder's slot that stands free while others run, found to cost more than the turns saved.

## Which sessions are checked (2026-12-04, 468 T81 and 470 T110; 2026-12-21, 500 T29)

- **Weighed**: every session's Stop, against the coordinating session's alone.
- **Taken**: `coordinator_only`, in three steps: a session the lane's runner started (468 T81), a headless `claude -p`, held some 300 s
  after its last word by the check (470 T110), and a session another session started, read until then as the coordinator (500 T29).
- **Reopens**: a coordinator run headless.

## An answered question that still held its tasks (2026-12-13, 477 T507)

- **Weighed**: a question to the GM as a hold until its row's status moves, against until the GM has reviewed it.
- **Taken**: `waiting_unnamed` ends once the GM has reviewed the question: tasks named in answered rows were being passed over.
- **Reopens**: a task started on an answer that did not settle it.

## The runner's builders (2026-12-19, 494 T46)

- **Weighed**: what the session's transcript shows, against the lane's own record of its builders as well.
- **Taken**: `runner_counted`. The coordinator was told that nothing ran while five of the runner's builders held trees.
- **Reopens**: a dead builder whose tree and record keep the check silent.

## What the card takes from the check's code (2026-12-24, 524 T53)

- **Weighed**: a rule here for all that the idle check does, against the rules this decision recorded.
- **Taken**: the recorded rules alone. The naming of a stalled builder and the block for parked stages were never placed in a decision, and
  524 T96 is filed to place them.
- **Reopens**: 524 T96 placing them here.
- **Measurements**: how often the check spoke
  - `2026-12-24T17-22-54Z`: the firings since 2026-11-23, by kind
