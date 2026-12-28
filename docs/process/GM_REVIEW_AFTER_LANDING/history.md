## Landing before the GM's review (2026-10-10, 375 T22, plan D12)

- **Weighed**: a feature held open until the GM has answered, against a feature that lands with one box open for his review.
- **Rejected**: held open: features hung open too long over the questions sent up to him (432's `request.md`, where he tells why he
  asked for the review).
- **Taken**: `box_follows_rows`, `pending_state`, `review_recorded` and `overturn_moves_row` (375 FR-012). Every arbiter ruling was
  a row then; 432 ended that.
- **Reopens**: a landed feature whose row he overturns after later work was built on it.

## A row settled in conversation (2026-10-10, commit e89a6824e7, which no task records)

- **Weighed**: a row left until the GM runs the command, against the session recording what he said of it.
- **Taken**: `WORDS=`, his words kept on the row, `review_recorded`.
- **Reopens**: a row marked reviewed whose words do not speak of it.

## One row reviewed alone (2026-10-19, commit aa25b30476, which no task records)

- **Weighed**: marking every row of a feature at once, against marking the one row that is settled: row 60 of 385, a declined fix
  since built as 385 T83.
- **Taken**: `ROW=`, `review_recorded`.
- **Reopens**: a feature left with its box open and no row waiting, found by `make open-features`.

## A known drift is his to read (2026-10-26, 430 T06)

- **Weighed**: a drift judged known, its fix an open task, taken to an arbiter round, against landing it without one and listing it
  for the GM (430's `request.md`, item 6, and user story 6). 430 records no alternative to the row itself.
- **Taken**: a row in the task's feature, written by `make claims-known`, `rows_by_tool`.
- **Reopens**: a known drift he asks to decide before it lands.

## The queue holds his decisions, not the arbiter's log (2026-10-26, 432 T01, T02)

- **Weighed**: every arbiter ruling and fix as a row, against a row for a question alone, checked before it reaches him.
- **Rejected**: every ruling as a row: 443 of 465 open rows were not his, and he had concluded he should ignore the queue (432's
  `request.md` and `spec.md`).
- **Rejected**: his decisions read from the ranking's hand-edited flags: 374#60, ruled held for him, was never listed, because its
  `held` key was not read (432's `spec.md`, its Why and FR-004). 432 D2 ended that reading.
- **Rejected**: a declined fix put straight to him: it wants his decision, so it takes the same check as any question (432 FR-001).
- **Taken**: `rulings_stay_logged`, `for_gm_asked`, `question_judged` and `decisions_listed_first` (432 D1 to D4).
- **Reopens**: a decision of his found in a ruling with no `for_gm`, or a queue he again says is not worth reading.

## The door enforced at the landing and at the turn's end (2026-10-26, 432 T03, D5)

- **Weighed**: where an unjudged question and an untold one are caught. 432 D5 names the push gates and the Stop and records no
  alternative to either.
- **Taken**: the push for the first, `owed_question_holds`; the Stop for the second, once a message, `kept_named`.
- **Reopens**: an owed question found on `main`.

## A new row behind a ticked box (2026-10-26, 432 T06, and commit 1927459463)

- **Weighed**: a ticked box left as it is when a row is added, against opening it again.
- **Rejected**: left as it is: a question carried into a closed feature would sit behind a ticked box.
- **Taken**: the box opened again, `box_follows_rows`; and `make gm-reviewed` ticks a box with or without `[lands-open]`.
- **Reopens**: a third form of the box.

## A kept question whose premise was overturned (2026-11-05, `ask:444-gm-review-supersede`, commit 1b110a69a3)

- **Weighed**: a verdict on owed rows alone, against a way to close a kept row the record had overturned.
- **Rejected**: owed rows alone: 444's row 13 stayed listed as the GM's decision after the record overturned it.
- **Taken**: `SUPERSEDED_BY=`, `kept_superseded`.
- **Reopens**: a kept question superseded by one that does not ask what it asked.

## Which question a push answers for (461 T37, 468 T105, 468 T118, 501 T32)

- **Weighed**: at a hand-in, the difference from `main` against the base the hand-in names (461 T37); for a frozen batch, its own copy
  of the row against a verdict recorded since (468 T105), and for a bisected part of a batch, a stop against reading what a later
  change of the batch settled (468 T118); and at a filing, no check against the push's own (501 T32).
- **Rejected**: the difference from `main`: it could refuse a hand-in for another staged task's question.
- **Rejected**: the batch's own copy alone: lane-123 was refused on 2026-12-03 and refused again at its restart, since the
  verdict recorded on `staging` after the batch froze could never enter it.
- **Rejected**: no check at a filing: a filing that trips a row of the landing's first pass puts it on `develop`, where it refuses
  every batch.
- **Rejected**: the stop: lane-125's part held a question that a later change of the same batch had settled.
- **Taken**: the named base, the verdict on `develop` or `staging`, the batch's later change, and the filing asked too,
  `owed_question_holds`.
- **Reopens**: a batch refused twice for one question.

## The box with no row behind it (2026-12-06, 477 T08)

- **Weighed**: the box left open in `tasks.md` where no row waits, as in 385, 413, 431, 450 and 453, against a tick that closes it.
- **Rejected**: left open: the state rule already read such a feature as closed, so its `tasks.md` said otherwise.
- **Taken**: the last task's tick ticks the box after the closing check, as `make gm-reviewed` does, `box_follows_rows`.
- **Reopens**: a box ticked over an unreviewed row.

## The box and the overturned row, as decided or as built (2026-12-24, 522 T08)

- **Weighed**: the card stating what `gm_review.rs` does, against the card stating what 375 FR-012 and 432 T06 decided.
- **Rejected**: what the code does: no ruling lets a new row sit behind a ticked box, and an overturned row in a closed feature is
  work nobody takes up.
- **Taken**: `box_follows_rows` and `overturn_moves_row` as decided; the two faults of the code are 522 T91's.
- **Reopens**: a ruling that a closed feature may take an overturned row.
- **Measurements**: the queue as it stood, and what the Stop refused.
  - `2026-12-24T08-10-23Z`: 76 questions asked, 64 kept and 12 cut, none owed; 18 kept ones open; `kept-unnamed` fired 11 times.

## Where the code and the text disagreed at the close-out (522 T08, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `ensure_box` in `gm_review.rs` (523 T56): decided: "which brings the feature its one GM-review box". `reviewed` in `gm_review.rs` (523 T56): decided: "an overturned one becoming an open row of another feature". `unnamed` in `escalation_hooks.rs` (523 T58): decided: "named in that turn's final message by `escalation_hooks.rs`".
- **Taken**: the text stands, decided before the conversion ("which brings the feature its one GM-review box"; "an overturned one becoming an open row of another feature"; "named in that turn's final message by `escalation_hooks.rs`"), and the code is to follow, filed as 523 T56, 523 T58.
- **Rejected**: the text brought to the code: it would accept what the faults do: a new row or question waits behind a ticked box, or with
  no box, so the feature can read closed while a row still waits for the GM; a wrong write passes: the overturned finding is written to
  the same feature, a closed one or specs/found.jsonl, and its row is marked reviewed, so no open feature carries the work; the Stop
  passes a turn that leaves a kept question untold when another id in the message begins with its id.
- **Reopens**: the GM says a row added after he ticked an unmarked box, or before a feature has tasks, should stay in the queue with no open box (523 T56); the GM overturns a row and asks that the rework stay in the feature that landed it, or in a closed one, not in another open feature (523 T56); the GM says that naming one kept question, such as 432#12, is enough to tell him of another whose id it contains, such as 432#1 (523 T58).

## The box and the overturned row built as decided (2026-12-24, 523 T56)

- **Weighed**: a feature with no `tasks.md` given one with the box alone, against its row refused until it has tasks; and, for a row of the
  standalone tasks, a box in their home or none.
- **Rejected**: the row refused: a question can come before a feature's tasks do, and it would be lost or filed where it does not belong.
- **Rejected**: a box in the standalone tasks' home: it is no feature and never closes, and `make gm-review` lists its rows (T56's plan).
- **Rejected**: the box counted as a task: a feature nobody has started would read done while it is open and closed once it is ticked.
- **Taken**: a `tasks.md` with the box alone, and none for the standalone tasks, `box_follows_rows`; `pending_state`; the overturn's target
  checked, `overturn_moves_row`.
- **Reopens**: a feature with work filed that reads `filed`, or a row of the standalone tasks he misses for want of a box.

## A held task whose time has come (2026-12-21, 501 T17)

- **Weighed**: the GM left to ask, against the session telling him; and, for the telling, the status line against the Stop.
- **Rejected**: left to ask: 495 T43 became his on 2026-12-19 and he was not told for two days, until he asked.
- **Rejected**: the status line: it shows the task at every refresh, and never to a reader of the final message.
- **Taken**: the Stop, once a task, `ready_task_named`. The GM asked to be told (501 `request.md`, 2026-12-19).
- **Reopens**: a held task he again has to ask after, or one told to him after he has answered it.

## Which tree the ready tasks are read in (2026-12-24, commit 3f3fea0ab0, which no task records)

- **Weighed**: the tree the shell stands in, against the coordinator's tree always.
- **Rejected**: the shell's: from the main checkout 495 T43 was said at 16 Stops, two days after he had signed it off.
- **Taken**: the coordinator's, `ready_task_named`.
- **Reopens**: a task told to him that the coordinator's tree shows answered.

## Where the rule on a held task belongs (2026-12-25, 528 T66)

- **Weighed**: this decision, `GM_ESCALATIONS_FILTERED`, `COORDINATOR_KEPT_AWAKE`, and `DECISION_RECORDED_WHERE_MADE`, the group the
  survey listed it in.
- **Taken**: this decision: it is `kept_named`'s rule, that he is told what waits for him, at a later moment.
- **Rejected**: `GM_ESCALATIONS_FILTERED`: it says what may reach him, not when he must be told.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: it shares the Stop alone.
- **Rejected**: `DECISION_RECORDED_WHERE_MADE`: a task becoming his is no decision.
- **Reopens**: a change to `kept_named` that leaves this rule standing for another reason.

## A question said once was forgotten, and an answer closed nothing (2026-12-25, S1530)

- **Weighed**: a further attempt at what `kept_named` and `ready_task_named` were for, that nothing asked of him is forgotten: a question named once and kept in its feature's rows, as it stood, against one list, said again until he answers; one level
  or three; and what holds a landing.
- **Rejected**: `kept_named`, a question named in the turn it was kept and not again: a message he missed was the end of it. 13 questions
  and 26 held tasks were forgotten so, the oldest question of 2026-11-07. `ready_task_named` failed alike, telling him once, but stays: it
  says a new thing.
- **Rejected**: an answer left for the session to record unasked: nothing tied his message to the question, so 11 he had answered stood
  open.
- **Rejected**: a list for each feature, folder or worktree, and any tracked file: "that should probably just be one list that's not in
  version control" (the GM, 2026-12-25).
- **Rejected**: `owed_question_holds`, a landing that waits on an unjudged question: "one that hasn't been through that independent check
  shouldn't stop a builder from handing in" (the GM, 2026-12-25).
- **Rejected**: `kept_superseded`, a kept question closed only by a later one of its feature: no source explained the limit, and most of
  the open ones were overtaken by events and not by a question.
- **Taken**: `one_list_outside_git`, `level_given`, `decided_then_told`, `whole_list_on_return`, `said_until_answered`, `answer_closes`
  and `seen_by_his_word`; `rows_by_tool`, `question_judged`, `review_recorded` and `decisions_listed_first` changed with them. Three
  hours, one hour and five words are GUESSES.
- **Measurements**: before it, 19 kept questions open, of which one was still his (449#8), 11 he had answered and the rest were overtaken
  or the session's; observed 2026-12-25, each open row read against what he said and what was built.
- **Reopens**: an open question older than a day that was not said to him on that day, which the self-assessment counts and wants none of;
  or his word that the list is said too often.

## What asks him nothing: a row he may read, or none of his queue (2026-12-25, S1526)

- **Weighed**: an accepted finding and a known drift kept in the GM's queue with its box, against standing where a ruling does.
- **Rejected**: his queue: neither asks him anything, and the queue's file is one all of a feature's tasks share.
- **Taken**: `rows_by_tool`, their tools writing them there, and `rulings_stay_logged` for the rest. A row of before is still listed to him.
- **Reopens**: an accepted finding he would have overturned that he learned of late.

## A box nobody waits on (2026-12-25, S1537)

- **Weighed**: a box written with a feature's first plan and kept until someone ticks it, against a box only where a row waits.
- **Rejected**: kept until ticked: of 26 finished features it held open on 2026-12-25, 15 never had a row and 11 had every row reviewed.
  Two held the box twice, which the tick, wanting exactly one, never ticked.
- **Taken**: `box_follows_rows`, a new box with no row refused and every such box ticked at the feature's end; and `review_recorded`, whose
  `ROW=` on the last waiting row ticks the box. That settles what "One row reviewed alone" says would reopen it.
- **Reopens**: a box the check refuses that did have something for him.

## His words on an overturned row, and a line that does not parse (2026-12-26, S1196)

- **Weighed**: `OVERTURN=` dropping `WORDS=`, with the words given first by `ROW=`, against keeping them on the row it marks; and a line
  that does not parse left out when a review writes the file, against kept in its place.
- **Rejected**: the two commands, which lose his words whenever the first is forgotten; and a refusal of a file with such a line, which
  would hold his review of every other row.
- **Taken**: `review_recorded`, both kept.
- **Reopens**: a line that does not parse found to hold a row he should have read, since no listing shows it.

## The row alone says that he is waited for (2026-12-26, S1536)

- **Weighed**: a further attempt after 375 T22, 432 T06, 477 T08, 523 T56 and S1537, not enough because the box 375 T22 put in said a
  second time what the rows say, and each later one kept it and mended one more way in which the two disagreed. The `GM review` box kept in a file of its own, or none. No open feature had an unreviewed row that day, and three (417, 444, 452) still
  had a box (`make gm-review`).
- **Taken**: `box_follows_rows`, `pending_state` and `review_recorded` changed: the state is read from the rows, and nothing writes a box.
- **Reopens**: a feature with an unreviewed row that reads closed.

## A held task told before its day was over (2026-12-28, S1682)

- **Weighed**: a further attempt after 501 T17, not enough because of a plain bug: the reading it asks gave his answer as the one thing
  left before it asked whether the day after a landing, which the task's line waits for, was over. The question asked last in that
  reading, against the day asked again by the list alone.
- **Rejected**: the list alone: the reading would still say that nothing but his answer holds a task which the day holds too.
- **Taken**: the question asked last, `ready_task_named`, its words unchanged. Found by reading; no such task was open that day.
- **Reopens**: a task told to him while something else its line names still holds it.

## A refusal that only the running check could answer (2026-12-28, S2461)

- **Weighed**: a further attempt after S1530, not enough because the rule was too loose: it refused a final message once for each wording,
  over any question not yet said, so Q11, `know` and unjudged, was refused eight times from 14:48:17Z to 14:49:43Z, seven of them after its
  `escalation-check` had been dispatched at 14:48:26Z. The check came back at 14:50Z and cut the question.
- **Rejected**: one refusal a question for each message of his: a kept question left out of the next end too would then go unsaid.
- **Rejected**: an unjudged question never refused: nothing would ask for its check.
- **Taken**: `said_until_answered` and `answer_closes`: no refusal over a `know` question, and none over an unjudged one while a check is
  out, for the 10 minutes a promise's check has. An `urgent` one is still refused, being said first and judged after. One his message may
  answer is too, since the session can close it without the check.
- **Reopens**: a `know` question that he was not told of on a day he wrote; or a refusal repeated over a question whose check is out.
