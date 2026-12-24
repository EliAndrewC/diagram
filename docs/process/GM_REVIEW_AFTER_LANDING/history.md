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

- **Weighed**: what a drift judged known, its fix an open task, leaves for the GM once the claims gate admits it (430, user story 6).
- **Taken**: a row in the task's feature, written by `make claims-known`, `rows_by_tool`.
- **Reopens**: a known drift he asks to decide before it lands.

## The queue holds his decisions, not the arbiter's log (2026-10-26, 432 T01, T02)

- **Weighed**: every arbiter ruling and fix as a row, against a row for a question alone, checked before it reaches him.
- **Rejected**: every ruling as a row: 443 of 465 open rows were not his, and he had concluded he should ignore the queue (432's
  `request.md` and `spec.md`).
- **Rejected**: his decisions read from the ranking's hand-edited flags: 374#60, ruled held for him, was never listed, because its
  `held` key was not read (432 D2).
- **Rejected**: a declined fix put straight to him: it wants his decision, so it takes the same check as any question (432 FR-001).
- **Taken**: `rulings_stay_logged`, `for_gm_asked`, `question_judged` and `decisions_listed_first` (432 D1 to D4).
- **Reopens**: a decision of his found in a ruling with no `for_gm`, or a queue he again says is not worth reading.

## The door enforced at the landing and at the turn's end (2026-10-26, 432 T03, D5)

- **Weighed**: where an unjudged question and an untold one are caught.
- **Taken**: the push for the first, `owed_question_holds`; the Stop for the second, once a message, `kept_named`.
- **Reopens**: an owed question found on `main`.

## A new row behind a ticked box (2026-10-26, 432 T06, and commit 1927459463)

- **Weighed**: a ticked box left as it is when a row is added, against opening it again.
- **Rejected**: left as it is: a question carried into a closed feature would sit behind a ticked box.
- **Taken**: the box opened again, `box_follows_rows`; and `make gm-reviewed` ticks a box with or without `[lands-open]`, since some
  were written without it and stayed open over reviewed rows.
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
- **Rejected**: the batch's own copy alone: lane-123 was refused twice on 2026-12-03 over a verdict already on `staging`.
- **Rejected**: no check at a filing: a filing that trips a row of the landing's first pass puts it on `develop`, where it refuses
  every batch.
- **Rejected**: the stop: lane-125's part held a question that a later change of the same batch had settled.
- **Taken**: the named base, the verdict on `develop` or `staging`, the batch's later change, and the filing asked too, `owed_question_holds`.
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
