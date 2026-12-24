## One map to an agent (2026-09-14, 248 T02, T03)

- **Weighed**: how to hold a rule the reviewer's contract already stated (248 request.md; 248 research R1, R3): refuse the wrong dispatch
  before it starts, hand over the right one, or force the calls into one message.
- **Rejected**: an escape, as other guards have (248 D1): no case wants several maps in one agent.
- **Rejected**: counting the owed maps alone (248 D2): a legacy map or a spot check would pass in the shape the GM named.
- **Rejected**: counting by bare names alone, or by snapshot folders alone (248 D2, 248 research R5): the first refuses a neighbor
  named for context, the second passes several maps named in prose.
- **Rejected**: refusing a serialized dispatch (248 D4): it is known only when the agents have run.
- **Taken**: `one_unit_each`, `units_counted`, `prompt_per_unit`, `sent_together` and `span_recorded`; the reasons are in why.md.
- **Measurements**: one settlement-review over four maps ran 655 s (observed 2026-09-14, 248 research R1).
  - `measurements/results/2026-12-24T16-45-04Z/`: 0 refusals and 0 serialized spans in 30 days, over 1 dispatch.
- **Reopens**: refusals of `one_unit_each`, or `reviews-serialized` records, above 5 of the last 50 landed tasks (10%, a GUESS, an upper
  bound: each taken as a task of its own).

## A turn held until every owed map was dispatched (2026-09-14, 248 T04; withdrawn 2026-10-12, 383 T05)

- **Weighed**: whether a turn may end with an owed map's review not sent (248 FR-003), and later whether the review lookup should run
  at each gate's start and turn's end at all (383 request.md, the GM's question on the lookup).
- **Rejected**: keeping the hold: it compared the work with main long before it was ready to land (383 FR-003).
- **Taken**: no hold. The lookup is asked at landing, at the hourly checkpoint, at a dispatch and by `make verify` (383 D5), so
  `sent_together` rests on the prompt files and the words that go with them.
- **Reopens**: an owed review found unsent at the push in more than 5 of the last 50 landed tasks (10%, a GUESS).

## A unit, not a map (2026-10-01, 294 T05)

- **Weighed**: what one agent is given once the whole-map review became five checks, each on its occasion (294 D4, E1).
- **Rejected**: one map to an agent, as before: a map can owe a check for each new element, and the glyph check judges one element.
- **Taken**: `one_unit_each`, `units_counted` and `prompt_per_unit` read a unit, a check and its subject, for all five agents.
- **Reopens**: a check whose subject one agent cannot judge without another unit's.

## Two places where the code does less (2026-12-24, 524 T50)

- **Weighed**: whether the card takes the code's behavior or the decision where they differ: the count by maps where a prompt has no
  `UNIT:` line, and the line `make verify` prints.
- **Rejected**: the code's behavior: no ruling chose either, and both let units be reviewed one after another.
- **Taken**: `one_unit_each` and `sent_together` as decided. The faults are filed as 524 T81 (the count) and 524 T80 (the line).
- **Reopens**: a ruling that a check may take several elements of one map in one agent.
