## A review's findings are filtered (2026-09-12)

- **Weighed**: the rule left in the review agent's contract and the research doctrine, where it stood and was disregarded, against
  a mechanism, after five items off two settlement reviews reached the GM and three came back as corrections (the GM, 2026-09-12,
  in part in `docs/gm-rulings/part-3.md`, "WHAT GOES TO THE GM, AND WHAT DOES NOT"; the rest recorded in this decision's own old text alone,
  `docs/process/GM_ESCALATIONS_FILTERED/decision.md` at 367ce0e13e).
- **Taken**: `review_filtered`, armed by the dispatch and disarmed by the filter's, for `why.md`'s reasons.
- **Rejected**: reading the session's prose for findings, which no hook can do.
- **Reopens**: `ESCALATION_OK` in the span of more than 10% of the last 50 landed tasks (a GUESS; a bound, each escape taken as a
  task of its own).
- **Measurements**:
  - `measurements/2026-11-26/escalation-levers/`: the filter on a cheaper model, which cut a question the recorded verdict had
    sent to the GM in 3 of 3 runs, at 2.7 times the tokens; it stays on its pinned tier.

## Owed only for findings left open (2026-10, 375 FR-007)

- **Weighed**: the filter owed for every review, against one owed only for a finding that is left open (375 D16).
- **Taken**: `disposed_review_passes`; still armed at the dispatch, so that a review whose row is never written stays armed.
- **Rejected**: taking `nothing` in a row as a disposal whatever its verdict, which could switch off an open finding.
- **Reopens**: a finding the GM should have had, found in a row that said it was disposed.

## A question with no review behind it (2026-10-26, 429)

- **Weighed**: a session's memory of the rule, against a guard on the final message, after a report of 2026-10-25 put two
  questions to the GM with no review behind it (429 `request.md`, the second guard it names).
- **Taken**: `question_filtered`, once a message (429 FR-002), its detector measured on 1,426 past final messages before it shipped.
- **Rejected**: the detector's first draft, which caught 5 of the 8 asks in the first labeled sample.
- **Reopens**: a labeled sample of 100 messages in which it misses more than 2 of 11 asks or raises an alarm on more than 5% of the
  rest (a GUESS).

## An offer is no question (2026-10-26, 429 amendment 1)

- **Weighed**: offers held to a question's tests, or let through unread, against a bar of their own (the GM, 429 `request.md`,
  amendment 1).
- **Taken**: `offer_significant` (429 FR-006); re-measured on 181 messages, 18 of 19 asks and the one offer were read as such.
- **Rejected**: a cap on how many offers a message may hold.
- **Reopens**: the GM saying that offers are too many, or that one he wanted was cut.

## Only the session's own review, once it is back (2026-11-23, 451 T183)

- **Weighed**: every review dispatch arming the filter, against the session's own alone; all 10 of that day's refusals were armed by
  builders' reviews, which the session never relays.
- **Taken**: `review_filtered` arms on the session's own dispatch, passes a Stop while that review is out and refuses once after.
- **Rejected**: a Stop that holds the session while it is right to wait.
- **Reopens**: a builder's review finding that reached the GM unfiltered.

## A statement is no ask (2026-11-25 to 2026-12-04, 451 T235, T272, T282, T299 and 470 T99)

- **Weighed**: the false alarms borne at a filter pass each, against exceptions for the forms seen: a line saying nothing waits on
  him (T235), a list's heading (T272), a report of an ask (T282), a figure of the time spent waiting (T299), a request that he finish a
  message that cut off (470 T99).
- **Taken**: `question_filtered` reads each as a statement; over the firings of 2026-11-25 and 26 the false ones fell from 6 of 18 to 1 of
  13 with no true ask lost (T282, T299).
- **Rejected**: excepting `for you to confirm`, a true ask (T272).
- **Reopens**: a true ask passed as one of these forms.

## Promises are held (2026-11-28, 461 T143)

- **Weighed**: promises left to the session, which dropped some that day, against a tooling task for each, which the GM feared would
  bury the work (`docs/process/reviews/escalation-check-promise.md`); the final message read alone, or the whole turn; an item
  matched to its promise by words, or by time and count.
- **Taken**: `one_off_owed` and `standing_change_ruled`, on the whole turn, an item owed for each line; the wait for the check
  bounded, since one that never returned would have passed every Stop.
- **Rejected**: the final message alone, two of the four promises to be caught having been said only mid-turn; one `make owe`
  answering for all of a turn's lines; the open items named at every Stop.
- **Reopens**: `OWED_OK` on restatements outnumbering first sayings in the guard log.

## Next steps the promise check held, let through (2026-11-29, 461 T150)

- **Weighed**: the verb `write` kept, dropped from the list or given a rule on its object, and whether a line that waits on the GM's word
  is read, after 3 of the 11 turns held on 2026-11-27 were no one-off put off.
- **Taken**: `one_off_owed` reads neither the writing of a task list or plan nor a deferral that waits on the GM's word.
- **Reopens**: a one-off dropped that was put off in one of those two forms.

## A task ruled FILE is ranked (2026-11-30, 461 T224)

- **Weighed**: a promise ruled FILE left to the queue, where its task could wait for days unenforced, against ranking the task.
- **Taken**: `standing_change_ruled`'s recorded FILE ruling tags its task `[bugfix]`, so that it is taken before ordinary work.
- **Reopens**: `[bugfix]` tasks from such rulings holding back mends of real faults.

## A kept question restated passes by its id (2026-12-01, 467 T22)

- **Weighed**: a second check for a question or offer already kept and said again in other words, against a pass for one that names
  its id.
- **Taken**: `question_filtered` and `offer_significant` pass a line naming a kept row's id; what an ad hoc check keeps takes an id too.
- **Rejected**: the pass for questions alone, as it stood, offers being restated as well.
- **Reopens**: a kept id named on a line that asks something else.

## The lane's own sessions are passed (2026-12-02, 468 T81)

- **Weighed**: a session the lane's runner started read as the coordinator, as the hooks did, against passing it.
- **Taken**: `review_filtered` and every other rule of the card pass such a session, for `why.md`'s reason.
- **Reopens**: such a session writing to the GM.

## An owed item is named only when due (2026-12-03, 468 T106, T132, T142)

- **Weighed**: every open item named at each Stop, which cost a session turn and which the GM called out (T106), against the due
  ones alone; a promise an open item already holds, held again or passed (T132); an item whose date and stated day disagree, or
  whose work an agent has out (T142).
- **Taken**: `one_off_owed` names a dated item once past its date and never an event in words, passes a promise that an open item
  holds by its id or its words, and passes an item whose work a running agent holds.
- **Rejected**: holding a Stop for an item not yet due.
- **Reopens**: an event's item forgotten because nothing named it.

## A required fix is never put to him (2026-12-13, 477 T502)

- **Weighed**: a round arbiter's process-fault remedy kept as a question because it stood against an earlier instruction of the
  GM's, against cutting it (the GM, answering 477#3, `specs/477-lane-builder-followups/request/01-2026-12-08-a-task-s-box-ticks-when-it.md`);
  kept, it froze landing for about 2 hours.
- **Taken**: `required_fix_cut`, in the filter's own rubric.
- **Reopens**: a fix carried out under it that the GM would have stopped.

## A ruling with no check behind it (2026-12-15, 477 T559)

- **Weighed**: the hold's one message for a promise not ruled, against one that says a ruling was recorded with no check; the session
  recorded two rulings and was held three times, taking the wording for the cause.
- **Taken**: `standing_change_ruled` names the ruling recorded unchecked, and quotes the promise as it was said.
- **Rejected**: matching a ruling to its promise by words, the hold reading rulings by their time.
- **Reopens**: a hold on a promise whose check has ruled it.

## The rules named (2026-12-24, 522 T07)

- **Weighed**: the card stating what the code does, against what was decided, where the two differ.
- **Taken**: the decision stands on the card, and two faults of the code are filed: `review_filtered`'s escape taken with no reason (516
  T47), and `question_filtered` and `offer_significant` not read while a review is armed (522 T93). Four behaviors of the
  same Stop that no decision records are filed for an owner (522 T94).
- **Reopens**: either fault ruled to be the intended behavior.
- **Measurements**:
  - `measurements/results/2026-12-24T08-04-11Z/`: the guard's firings since 2026-12-01.
