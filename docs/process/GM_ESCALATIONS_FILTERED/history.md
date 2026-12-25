## Promises are held (2026-11-28, 461 T143)

- **Weighed**: promises left to the session, which dropped some that day, against a tooling task for each, which the GM feared would
  bury the work (`docs/process/reviews/escalation-check-promise.md`); the final message read alone, or the whole turn; an item
  matched to its promise by words, or by time and count. The reasons below are 461 T143's plan section's,
  `specs/461-landing-lane/archive/plan-done/012-T35-T153.md`.
- **Taken**: `one_off_owed` and `standing_change_ruled`, on the whole turn, an item owed for each line; the wait for the check
  bounded, since one that never returned would have passed every Stop (D9).
- **Rejected**: the final message alone, two of the four promises to be caught having been said only mid-turn (D1); one `make owe`
  answering for all of a turn's lines (D4); the open items named at every Stop (D11).
- **Reopens**: `OWED_OK` given for a line that restates a promise the owed list already holds, in more than 5 of the last 50 landed tasks
  (10%, a GUESS that no source gives; a bound, each escape taken as a task of its own, though one promise can be escaped at several
  Stops). Its other uses, a step in hand or work waited on, are not counted.
- **Measurements**:
  - `measurements/results/2026-12-24T10-09-00Z/`: 10 of the 487 `OWED_OK` escapes since 2026-12-01 were for such a restatement, and
    none of the 125 in the span of the last 50 landed tasks.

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
- **Taken**: in the code alone, a line naming a kept row's id passes, an offer's as a question's; what an ad hoc check keeps takes an id
  too. No ruling was found for it: T22 names none, nor does commit 7157b64ee0 (2026-10-26), which first passed a kept question's id
  because two Stop checks refused each other's message. The proposal the GM approved that day (432 `request.md`, B) has a question filtered
  first and then named in that turn's final message, and says nothing of a later turn. So `question_filtered` and `offer_significant`
  stand as they were ruled.
- **Rejected**: the pass for questions alone, as it stood, offers being restated as well.
- **Reopens**: a kept id named on a line that asks something else.

## The lane's own sessions are passed (2026-12-02, 468 T81)

- **Weighed**: a session the lane's runner started read as the coordinator, against passing it; the task asked whether any hook beyond
  clone-sync's prompt and pool-idle's Stop did read it so. On 2026-12-21 (500 T29), the same for another session's child, a builder
  started by `claude -p --agent builder`, which was read as the coordinator and given its wake notice and owed line.
- **Taken**: `review_filtered` and every other rule of the card pass such a session, for `why.md`'s reason. For `review_filtered` this is
  within the GM's ruling of 2026-11-23 (451 `request.md`, "Stop hooks that keep the session busy"), who approved that the findings
  guard fires only for reviews the main session dispatched, once; T81's own line names no ruling. 500 T29 passes another
  session's child too, as no more the coordinator than the runner's session is; its line names no ruling. 502 T36 (2026-12-23) has
  the child told by its own `claude` process's environment.
- **Rejected**: telling the child by the hook's own environment, as 500 T29 did: it named the coordinator a child as well, which
  switched this guard off for it (502 T36).
- **Reopens**: such a session writing to the GM.

## An owed item is named only when due (2026-12-03, 468 T106, T132, T142)

- **Weighed**: every open item named at each Stop, which cost a session turn and which the GM called out (T106), against the due
  ones alone; a promise an open item already holds, held again or passed (T132); an item whose date and stated day disagree, or
  whose work an agent has out (T142).
- **Taken**: `one_off_owed` names a dated item once past its date and never an event in words, passes a promise that an open item
  holds by its id or its words, and passes an item whose work a running agent holds. Where the machine date and the day stated in
  the item disagree, the stated day is honored (T142).
- **Rejected**: holding a Stop for an item not yet due.
- **Reopens**: an event's item forgotten because nothing named it.

## A required fix is never put to him (2026-12-13, 477 T502)

- **Weighed**: a round arbiter's process-fault remedy kept as a question because it stood against an earlier instruction of the
  GM's, against cutting it (the GM, answering 477#3, `specs/477-lane-builder-followups/request/01-2026-12-08-a-task-s-box-ticks-when-it.md`);
  kept, it froze landing for about 2 hours.
- **Taken**: `required_fix_cut`, in the filter's own rubric.
- **Reopens**: a fix carried out under it that the GM would have stopped.

## A ruling with no check behind it (2026-12-15, 477 T559)

- **Weighed**: the hold's one message for a promise not ruled, against one that says a ruling was recorded with no check. The session
  recorded two rulings and was held three times, and T559's line took the wording for the cause, the hold quoting the promise with
  its code spans blanked. T559's plan section (`specs/477-lane-builder-followups/archive/plan-done/396-T559-T559.md`; commit
  2517795cdb) found from the transcript and the recorded rulings that no `escalation-check` had been dispatched, and that the hold
  reads a ruling by its time, never its words.
- **Taken**: `standing_change_ruled` names the ruling recorded unchecked, and quotes the promise as it was said.
- **Rejected**: matching a ruling to its promise by words, the hold reading rulings by their time.
- **Reopens**: a hold on a promise whose check has ruled it.

## The rules named (2026-12-24, 522 T07)

- **Weighed**: the card stating what the code does, against what was decided, where the two differ.
- **Taken**: the decision stands on the card, and two faults of the code are filed: `review_filtered`'s escape taken with no reason (516
  T47), and `question_filtered` and `offer_significant` not read while a review is armed (522 T93). The pass by a kept
  id, which no ruling allows, is filed too, to be ruled or taken out (523 T39). Two behaviors of the same Stop that no decision records,
  a held task named once its waits have landed and work said to be under way with nothing running, are filed for an owner (522 T94).
- **Reopens**: either fault, or the pass by a kept id, ruled to be the intended behavior.
- **Measurements**:
  - `measurements/results/2026-12-24T08-04-11Z/`: the guard's firings since 2026-12-01.

## Where the code and the text disagreed at the close-out (522 T07, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `escalation_hooks.rs` (522 T93): `stop` calls `ask_unfiltered` only where `armed.is_empty()`: with a review armed, out, already refused for, or just found disposed no question or offer is read. `ask_unfiltered` in `escalation_hooks.rs` (523 T44): the OFFER UNFILTERED refusal says only to dispatch the filter and names no significance test. `pretool` in `escalation_hooks.rs` (523 T44): `prompt.contains("ESCALATION_OK")` disarms on the bare token, with no reason, and on a prompt that only mentions it. `stop` in `escalation_hooks.rs` (523 T44): the state holds one armed review, and `arm` overwrites it, so with two reviews dispatched the first is never held for: it returns while the second is out and the Stop passes, and the second's disposed rows disarm both.
- **Taken**: the text stands, decided before the conversion ("A QUESTION TO THE GM IS FILTERED, REVIEW OR NO REVIEW"; "a message carrying only offers is refused once with the SIGNIFICANCE instruction"; "escape `ESCALATION_OK` with a reason"; "dispatch ARMS a requirement and an `escalation-check` dispatch DISARMS it; the turn may not close in between"), and the code is to follow, filed as 522 T93, 523 T44.
- **Rejected**: the text brought to the code: it would accept what the faults do: a question in the final message reaches the GM unfiltered whenever a review is pending or has just been disposed of; the session is not told that a minor offer should be dropped, so it spends a filter pass on one it could have cut; a review's findings can reach the GM unfiltered with no reason given or recorded; the first review's open findings reach the GM unfiltered.
- **Reopens**: the GM rules that a question sent while a review is armed or just disposed of needs no filter of its own (522 T93); sessions refused over an offer drop the minor ones as often without the significance words in the refusal as with them (523 T44); a review dispatch carrying a true `ESCALATION_OK` reason is refused because the reason's form could not be read, and the bare token would have let it run (523 T44); two reviews dispatched together are each refused for, and the second refusal only repeats a filter pass that had already read both reviews' findings in one draft (523 T44).

## A lapse admitted with nothing that mends it (2026-12-24, 526 T43)

- **Weighed**: the GM's ruling (RN-262, 526 T43's line) that a problem the session names comes with its fix. A longer list of words,
  against a small model reading each message to him; a hold at the Stop, against one from the background check; every fault, against
  the session's own lapses alone; one read, against three that agree.
- **Taken**: `lapse_mended`. Haiku reads from the background check, three reads agreeing, on the session's own lapses.
- **Rejected**: words, since an admitted fault has none of its own; the Stop itself, whose guards share one second, while the message is
  before the GM by then; the faults of tools and processes, all 3 holds on them wrong (filed as 526 T64); the
  messages of turns the GM did not start, 5 holds in 300 long ones, 2 right at most, and 2 in 300 one-line ones, neither right (filed as 526 T81); one read, which held 30 of
  244 messages, about a third of them rightly, or passed the message the GM named.
- **Reopens**: holds found wrong, read beside their messages, in the span of more than 10% of the last 50 landed tasks (a GUESS; a
  bound, each hold taken as a task of its own); or a lapse the GM meets that it passed.
- **Measurements**:
  - `measurements/results/2026-12-24T20-55-00Z/results.md`: 11 holds in the last week's 488 messages, 7 right; 5 in the 255 before, 4 right.

## The turns the GM did not start stay unread (2026-12-25, 526 T81)

- **Weighed**: `lapse_mended` read on those turns too, by a prompt of their own that asks for the session's own lapses alone, or on the
  messages that admit a fault in set words; against leaving them unread. It was to go live only where most holds were right.
- **Taken**: unread, as before. There such a message nearly always says what mends the lapse.
- **Rejected**: both readings: 6 messages held of 755 read, 1 of them rightly.
- **Reopens**: a lapse the GM meets, with nothing that mends it, in a message of a turn he did not start.
- **Measurements**:
  - `measurements/results/2026-12-25T11-10-00Z/results.md`: 3 held of 700 drawn at random, none right; 3 of the 87 that admit a fault, 1 right.

## A tool's fault named with nothing that mends it (2026-12-25, 526 T64)

- **Weighed**: the faults of tools and processes left alone, as 526 T43 left them after 3 wrong holds, against a prompt of their own; Haiku,
  Sonnet or Opus to read it.
- **Taken**: `lapse_mended` holds them too. Opus is asked twice of each sentence the first read left unanswered, after the session's own half,
  which is unchanged; where that read lists three problems, its limit, it is asked again for them all. One hold names every fault held.
  Its holds are logged as `fault-unmended`, the other half's as `lapse-unmended`.
- **Rejected**: the first read's three problems alone, which left out 1 fault in 768 messages; Haiku, which held none of the
  week's twice over; Sonnet, which held 1 of the week's 2; one prompt for both kinds of fault, whose holds on tools were wrong when 526 T43 measured it.
- **Reopens**: `fault-unmended` holds found wrong, read beside their messages, in the span of more than 10% of the last 50 landed tasks
  (a GUESS; a bound, each hold taken as a task of its own).
- **Measurements**:
  - `measurements/results/2026-12-25T10-30-00Z/results.md`: 7 messages held in five runs over 768, all right, 4 of them blind.

## Every unanswered sentence asked whether it is a lapse (2026-12-25, S107)

- **Weighed**: the session's own lapse asked of the first unanswered sentence alone, as 526 T43 built it, against every sentence the first read
  left unanswered, and against those only the longer list names too. It was to go live only where most of the holds it adds are right.
- **Taken**: `lapse_mended` asks it of every sentence the first read left unanswered. 9 of 11 holds were right over seven first reads.
- **Rejected**: the first alone, which left a second lapse of the same message unnamed; the longer list's own sentences, 4 of 16 holds right.
- **Reopens**: `lapse-unmended` holds on a sentence after the first found wrong as often as right, read beside their messages, over the first
  10 of them (a GUESS): so few were measured that 2 of the 5 no other read holds were wrong.
- **Measurements**:
  - `measurements/results/2026-12-25T18-00-00Z/results.md`: 768 messages, 7 distinct sentences held, 5 right.

## A question our own documents answer (2026-08-24, 516 T72)

- **Weighed**: a ruling asked for whenever a session is in doubt, against the written answer followed unless there is a specific reason not to.
- **Taken**: `answered_question_cut`. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-08-24.md`. A session had read what the code's
  own comments say a paddy's tint means, found it clear, and queued a ruling on it all the same.
- **Rejected**: the rule left in `docs/guidance/research/research-doctrine/part-1.md` alone, where the filter, which cuts the items, did not read it.
- **Reopens**: a question cut under this rule whose written answer proves wrong, where the session had a reason to doubt it and it was not told to him.

## The line `OWED_OK`, or what the hook can see (2026-12-24, the GM; in no task, the commits that add this entry)

- **Weighed**: the escape as a line of the final message, against the hook looking for what carries the work, and a command for the
  rest. The GM asked at 2:35 PM ET whether a line on every message was a fault; his words stand in the message of the commit that adds
  this entry.
- **Rejected**: the line. It stood in 0, 188 and 620 of the 265, 420 and 620 final messages of 12-22, 12-23 and 12-24. The rule's
  replay over each day reads a deferral in 10 of 361, 17 of 574 and 24 of 824. The rule held six Stops from 12-21 to 12-24, each while a
  job or agent ran, and none found work that was forgotten.
- **Taken**: `one_off_owed` as the card gives it. A message that still carries `OWED_OK:` or `UNFILED_OK:` is refused once a session.
- **Reopens**: a one-off lost while a job ran, or `make stop-pass RULE=owed` in the span of more than 10% of the last 50 landed tasks (a
  GUESS; a bound, each pass taken as a task of its own).

## The length of a pass's reason (2026-12-25, 524 T13)

- **Weighed**: whether the reason given to `make stop-pass` has a longest length. The GM's words are in
  `specs/524-lane-builder-followups-15/request.md`.
- **Rejected**: no bound: the lines `OWED_OK` and `UNFILED_OK` had none, and carried long lists.
- **Rejected**: a bound on every escape of a final message: the GM named these two alone.
- **Taken**: under 100 characters, in `one_off_owed`, for both holds the command passes.
- **Reopens**: a pass refused for its length whose reason could not be said shorter.

## The turns that the GM did not start (2026-12-25, S153)

- **Weighed**: a line at the prompt, a refusal at the Stop, or the wish kept in memory. The wish is note RN-253 of
  `docs/process/reviewer-notes/part-21.md`.
- **Rejected**: memory: from 8:44 to 9:07 AM ET of 2026-12-25 the session wrote 34 messages where about 10 belonged, 11 of the rest on its
  own housekeeping.
- **Rejected**: a refusal at the Stop: the GM has the message by then, and the refusal makes one more turn.
- **Rejected**: the line at every notice: one that comes while a turn runs would say again what the turn's opening said, or say it in a
  turn of the GM's.
- **Taken**: `unasked_turn_quiet`.
- **Measurements**: before the line, words written a turn the GM did not start: 136 on 12-22 (28,378 over 208), 152 on 12-23 (70,621 over
  466), 124 on 12-24 (74,672 over 602) and 69 by 10:20 AM on 12-25 (16,869 over 244); measured 2026-12-25 (`make session-turns`, every
  cause but the GM).
- **Reopens**: `make session-turns` showing no fewer words a turn the GM did not start in the week after it lands than in the week before,
  or something the GM needed that was left unsaid.

## The turns that end with nothing to say (2026-12-25, S1509)

- **Weighed**: the line leaving it to the session to be silent, against the line saying how such a turn ends.
- **Rejected**: the first: such turns ended with "Nothing for you yet.", and the GM wrote "I'm still seeing some chattiness in the terminal
  also" the day the line landed.
- **Taken**: `unasked_turn_quiet`, with no line before a command and no text at the end, or a lone `.`.
- **Measurements**: before it, lines written a turn the GM did not start: 2.2 on 12-22 (462 over 208), 1.9 on 12-23 (880 over 466), 1.7 on
  12-24 (996 over 602) and 1.6 by 12:06 PM on 12-25 (456 over 289); measured 2026-12-25 over the session's transcript with `jq`, by the
  rule `make session-turns` now counts by.
- **Reopens**: `make session-turns` showing no fewer lines a turn the GM did not start in the week after it lands than in the week before.

## A turn ends with no text, never a lone mark (2026-12-25, S1532)

- **Weighed**: the lone `.` S1509 allowed "where the harness needs some", against no text at all.
- **Rejected**: the `.`: the GM, shown one: "that is just the worst of both worlds". That the harness needs text was never tried.
- **Taken**: `unasked_turn_quiet` with no text.
- **Measurements**: Claude Code 2.1.358, 2026-12-25: in a terminal an empty end stands (1 trial); headless it is answered once with "no
  visible output", and a second stands (6 of 6 on Opus 5.6, on a slightly longer draft of the line).
- **Reopens**: `make session-turns` showing a lone mark, or a later harness that refuses an empty end.
