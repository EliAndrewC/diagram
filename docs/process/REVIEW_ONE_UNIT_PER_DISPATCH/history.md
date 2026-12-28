## One map to an agent (2026-09-14, 248 T02, T03)

- **Weighed**: how to hold a rule the reviewer's contract already stated (248 request.md; 248 research R1, R3): refuse the wrong dispatch
  before it starts, hand over the right one, or force the calls into one message.
- **Rejected**: an escape, as other guards have (248 D1): no case wants several maps in one agent.
- **Rejected**: counting the owed maps alone (248 D2): a legacy map or a spot check would pass in the shape the GM named.
- **Rejected**: counting by bare names alone, or by snapshot folders alone (248 D2, 248 research R5): the first refuses a neighbor
  named for context, the second passes several maps named in prose.
- **Rejected**: forcing the calls into one message (248 D4, 248 research R3): a hook cannot launch an agent, split one call into
  several or make a session put several in one message.
- **Rejected**: refusing a serialized dispatch (248 D4, 248 research R3): by the time it can be judged the agents have run.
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

## Four or more of one type as one workflow (2026-10-17, 383 T52, T53)

- **Weighed**: every owed unit's agent launched by hand, the first alone and the rest in the next message (383 plan D42), or every
  Agent call in one message, however many (the rule of 2026-09-14), against one workflow for four or more of one type (383 amendment
  7, plan D46, D47).
- **Rejected**: the first alone: the extra turn of the main session costs more than it saves (383 FR-042;
  `AGENT_WAVE_THROUGH_WORKFLOW` holds the figures).
- **Rejected**: every Agent call in one message, however many: each agent launched by hand can wake the main session when it
  finishes, and each wake reads the session's whole context again, where a workflow wakes it once (383 amendment 7, 383 research R20;
  `AGENT_WAVE_THROUGH_WORKFLOW` holds the figures).
- **Taken**: `sent_together` sends four or more of one type as one `check-wave` workflow; two or three stay Agent calls in one message.
  The GM adopted the recommendation on 2026-10-17 (383 `request.md`, "Amendment 7"; 383 `spec.md`, "Amendment 7 approved").
  FR-043 states it as the rule, and commit `3fddff1d15` built it.
- **Reopens**: `AGENT_WAVE_THROUGH_WORKFLOW`'s `wave_through_check_wave` withdrawn or its number changed.

## Two places where the code does less (2026-12-24, 524 T50)

- **Weighed**: whether the card takes the code's behavior or the decision where they differ: the count by maps where a prompt has no
  `UNIT:` line, and the line `make verify` prints.
- **Rejected**: the code's behavior: no ruling chose either, and both let units be reviewed one after another.
  The count: a hand-written `glyph-check` prompt naming two elements of one map and no `UNIT:` line goes to one agent, which reviews
  them one after another.
  The line: a session following it may send the owed reviews one after another and wait longer for the set, with only a
  `reviews-serialized` record to show it.
- **Taken**: `one_unit_each` and `sent_together` as decided. The faults are filed as 524 T81 (the count) and 524 T80 (the line).
- **Reopens**: a ruling that a check may take several elements of one map in one agent.
- **Reopens**: the count: a hand-written prompt for one element is refused as two units because it names a second element of the same map only
  for comparison.
- **Reopens**: the line: owed review agents sent in one message as told finish later, or fail more often, than the same units' agents sent in
  separate messages.

## Where the code and the text disagreed at the close-out (524 T50, drift run 2)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `Invoking a review agent: launch it EARLY, in the background, and never wait on it` in `part-1.md` (526 T26): "Four or more of one type go as ONE workflow" has no exception.
- **Taken**: the text stands, decided before the conversion ("says to dispatch N agents in one message"), and the code is to follow, filed as 526 T26.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session with four owed size-audits or fix-checks is sent to a workflow that does not take the type, and loses a turn finding the Agent-call route.
- **Reopens**: the GM adds `size-audit` and `fix-check` to the jobs `check-wave` is authorized to run, so four of either can go as one workflow (526 T26).

## The printed lines say it (2026-12-28, S1404)

- **Weighed**: a further attempt after 248 T03, not enough because a plain bug: the line left the rule out. Which printed
  lines that name several owed review agents say how they are sent.
- **Taken**: `sent_together`, unchanged, now said by the line of `make verify` (filed as 524 T80) and by the hold over units the last
  checkpoint owed.
- **Reopens**: `reviews-serialized` records above 5 of the last 50 landed tasks (10%, a GUESS), the lines saying it.
