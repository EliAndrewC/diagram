## A lapse admitted with nothing that mends it (2026-12-24, 526 T43)

- **Weighed**: the GM's ruling (RN-262, 526 T43's line) that a problem the session names comes with its fix. A longer list of words,
  against a small model reading each message to him; a hold at the Stop, against one from the background check; every fault, against
  the session's own lapses alone; one read, against three that agree.
- **Taken**: `lapse_mended`. Haiku reads from the background check, three reads agreeing, on the session's own lapses.
  Answers RN-163 with `lapse_mended`. Answers RN-262 with `lapse_mended`.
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
- **Taken**: `unasked_turn_quiet`. Answers RN-253 with `unasked_turn_quiet`.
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

## An urgent question said before it is judged (2026-12-25, S1530)

- **Weighed**: every question judged first, against an urgent one said first and judged after.
- **Rejected**: every one judged first: something is being lost while an urgent question waits, and the check takes minutes.
- **Taken**: the id of an `urgent` question on the one list passes, `question_filtered`. The GM asked for the level that day: "some things
  that really are urgent and probably I need to be asked more frequently".
- **Reopens**: escalation-check cutting an urgent question, or lowering its level, more often than it keeps one.

## A turn's text kept off the screen, unless a mark opens it (2026-12-25, S1588)

- **Weighed**: a count of such lines and the last one written, told at the next turn; or `MessageDisplay`, Claude Code's hook on what the screen
  shows.
- **Rejected**: the count: replayed on the coordinating session's own context, 3 of 3 turns spoke all the same.
- **Rejected**: hiding every text: an answer owed to the GM would be lost with the rest.
- **Taken**: `unasked_turn_quiet`: shown under a mark alone, the rest listed at the GM's next message. The GM: "are the chattiness fixes
  intended to be in place? Because I have got to say, this session looks pretty chatty to me".
- **Measurements**: S1532 did not work: from its landing at 1:13 PM ET to 2:58 PM, 39 of 39 such turns spoke, 65 words a turn, 63 before it.
  Five had ended empty, were told by the harness to "produce a user-visible response", and spoke. With the marks, 6 replayed turns showed 2
  texts, one of them only because the replay lacked a tool; none of the 4 held was news. Counted 2026-12-25 over the session's transcript. The first
  13 such turns after it landed: 5 showed a message, 44 words a turn, 321 of the 575 words in one list the GM had asked for; none of the 8
  texts held was news. That is over the bar below, and is judged at 100 turns (`docs/process/audits/unasked-turns-shown.md`). The half-hourly
  timer's turn was taken for the GM's, its mark keeping 200 characters of the prompt, and is known by those now.
  - `measurements/results/2026-12-26T23-03-00Z/results.md`: the first 100 such turns (S1746), 19.7 words a turn, 13 showing a message, none of 97 held texts
    news: kept, no mark narrowed. In the 70 after them 42.7 words a turn and 1 of 33 held texts news, for the look at 1,000 turns (S2058).
- **Reopens**: over 30 words shown a turn or 1 turn in 3 showing any, news the GM had to ask for that a held text said, or a harness without
  that hook.

## A correction of the GM's names the question that missed it (2026-12-25, S1784)

- **Weighed**: the GM's order: "we want process based enforced fixes for all of this, including for what our checklists and procedures need
  to be to ask the correct questions next time". A small model against a large one; the answer as a line of the message against a command.
- **Taken**: `correction_names_question`. Opus reads his words twice, and a third read finds one said again.
- **Rejected**: Haiku, which twice held words that correct nothing; a line of the message, which he would read.
- **Measurements**:
  - `measurements/results/2026-12-26T00-50-00Z/results.md`: 187 of his turns, 43 held, 40 of them rightly; 3 of the 43 said again, all found.
- **Reopens**: over a quarter of the first 20 rows answered `NONE=` (a GUESS), read on 2027-01-08 (`docs/process/audits/question-misses.md`).

## The question is named by one helper a day (2026-12-25, S1791)

- **Weighed**: the session asked at once, as S1784 built it, against one helper a day that answers all the rows together.
- **Taken**: `correction_names_question`: the rows gather, the lane's runner starts the helper, and a row open two days files a task by itself.
- **Rejected**: the wake and the refused Stop: about 29 a day by the trial, on an answer that is not the session's alone to give.
- **Rejected**: a task for each row left two days: a helper that failed for two days would file some 58.
- **Measurements**:
  - `measurements/results/2026-12-26T01-05-00Z/results.md`: the 43 held turns read again by another builder, 41 rightly held. At nine in ten or
    more the prompt's wording stands.
- **Reopens**: over a quarter of the first 20 rows answered `NONE=`, or any row filed by its two days (each a GUESS), read on 2027-01-08
  (`docs/process/audits/question-misses.md`).

## A wake says on the screen what came, and whether it was needed (2026-12-25, S1832)

- **Weighed**: the GM's words, about 11 PM ET: "Why do I keep seeing Stop hook feedback messages? If those are necessary then I would prefer
  not to have their contents hidden from me, since that makes it impossible for me to know whether they are superfluous or not at a glance."
- **Rejected**: the waking hook's own `systemMessage`: Claude Code 2.1.358 drops it. `rewakeSummary`, the settings' own label, is one fixed text.
- **Rejected**: the program saying whether a wake was needed: it saw a command run in all four of the needless ones that day.
- **Taken**: `wake_said`. The prompt hook's `systemMessage` stands under the label, and the session adds its verdict.
- **Measurements**: one throwaway session of 2.1.358 on 2026-12-25, its screen read: the prompt hook's line stood under the label, the waking
  hook's nowhere. Of 8 watchdog wakes from 9:40 to 10:55 PM ET, 4 needed nobody (the coordinating session's count).
- **Reopens**: a wake with no `Woken:` line; a verdict missing from 1 in 5 (a GUESS) of the wakes that opened a turn; or a later Claude Code that shows a wake's text itself.

## A complaint is closed by what the GM sees (2026-12-26, S1842)

- **Weighed**: a rule that the session look before it says done, against a record that a number and a fresh reader close; a complaint read by its own
  prompt, against one more answer of the read for corrections.
- **Taken**: `complaint_proved`. Its own prompt, so that the measured one for corrections stands. Two agents, so that who tries a number did not choose it.
- **Rejected**: the prompt's first wording, which held 53 of 231 messages, one of them praise ("it looks already much improved!"); asking the GM whether
  it is gone, which is the asking they complained of; a wake or a held Stop for the steps, which would add to the chatter.
- **Measurements**:
  - `measurements/results/2026-12-26T06-00-00Z/results.md`: turns an hour that drew a line answers not done on all ten times the chattiness was called
    done; 31 of 231 messages held as complaints, and each of the 11 said again of the chattiness joined to its first.
- **Reopens**: 1 of the first 5 closed raised again, or none closed by 2027-01-08 (each a GUESS; `docs/process/audits/complaints.md`).

## News for the GM stays till they are shown it (2026-12-26, S1897)

- **Weighed**: a helper's question for the GM came at 08:02Z while they slept. The session answered "NOT NEEDED ... I'll cover it in the morning
  report", and nothing held it after. Also the first complaint's first moment, 2026-12-24T14:21Z with words of 2026-12-26T04:22Z.
- **Rejected**: the session told to write it down, the step it had just left out; `make owed-done` with a reason, since "not needed" is one; the
  list of questions to the GM, whose rows owe `escalation-check` and wait for an answer, where most news wants none; the news' whole text asked
  for, since the session may rightly say it shorter.
- **Rejected**: a third of the words alone: the facts of that question, told without it, held 13 of its 21 words (the plan's reviewer).
- **Rejected**: the item waking the session or going to a helper as other due ones do: a helper could only hand it back.
- **Taken**: `gm_news_kept`, an owed item of its own kind; and in `complaint_proved`, a moment read from the transcript.
- **Reopens**: news closed that the GM says they were not told, or told to them twice (a third of the words is a GUESS).

## A wake's verdict is counted on whichever line it stands (2026-12-26, S2057)

- **Weighed**: S1746's look: 39 of 40 wakes had their verdict and `make session-turns` found 29, over the 1 in 5 at which `wake_said` goes.
- **Taken**: the two counts, `make session-turns` and `make screen-turns`, read every line of a text and take its first verdict; `wake_said` is unchanged.
  The kept counts are made again once.
- **Rejected**: the screen reading so too: a marked message is shown whole already. The session told to open with its verdict: the prompt asks
  it to end with one, and the ten that did were right.
- **Measurements**: on 2026-12-26, over the session's transcript from 04:44Z, 40 texts held a verdict, 30 of them on the first line and 10
  under a mark; none stood elsewhere.
- **Reopens**: a verdict that a reader finds and the count does not.

## Row 7 mends question 1 of the Measurement list (2026-12-27, S2116)

- **Weighed**: a choice that rested on today's costs while we were bringing them down: a question of its own, or words in one that is asked
  already. A first attempt; S1784 and S1791 built the record that this row stands in.
- **Taken**: `correction_names_question` served: question 1 asks it before the start, of a quick count too.
- **Rejected**: a twelfth question: a quick count would not be asked it, and question 1 already asks which answer leads to which choice.
- **Rejected**: question 6, which asks whether two sides are alike: both sides stood at today's cost there.
- **Taken**: the page was full, so its trial on five past cases went to `docs/process/question-lists/measurements-tried.md`.
- **Reopens**: a later row of `make question-misses` that names question 1 for a choice weighed at a cost we were bringing down.

## A ruling of the GM's is asked whether it covers the case (2026-12-28, S2115)

- **Weighed**: a first attempt at row 5 of `make question-misses`, for `correction_names_question`: he kept plan
  reviews because the measurements supported them, and that was read as every change needing one. The lists asked only whether he had
  ruled. Where to ask it: a fourth question of `docs/process/question-lists/aim.md`, the second one's words, or each list that asks for his rulings.
- **Taken**: the second question's words, and the small change's `**Aims.**` form in `docs/instructions/builder/fix.md`. That question already
  asks whether a thing should be there at all, which "the GM ruled it" was taken to settle.
- **Rejected**: a fourth question: `**Aims.**` paragraphs, the tools and their tests count three, for one more line of the same thought.
- **Rejected**: the lists that ask for his rulings: ten copies, and a small change answers none of them.
- **Reopens**: a ruling of his applied to a case that he says it did not cover, in work whose Aim list was answered.

## What the session tells the GM, sampled for what it rests on (2026-12-27, S2164)

- **Weighed**: for each of five faults, a rule, a hook or neither: a figure with no source and no guess label (RN-060); a cause stated unchecked
  (RN-060); a verdict before its measurement (RN-046); "it is running" said without a look (RN-135); a builder left waiting on a ruling that only the
  session can give (RN-262).
- **Taken**: work for one of them. A cause, or how a tool works, told from memory is 17 of the 35 things the session took back, and no rule asks for
  a look first: S2176 is to try a reader for it, as `lapse_mended` was tried, and make it live only where most of its holds are right.
- **Rejected**: a hook on figures: 17 messages of 50 held, 2 rightly. One on verdicts: none of the 50 gave one early, and `complaint_proved` refuses
  the word "done" where it did most harm. One on "it is running": 25 of 27 had looked or just started it, and
  `COORDINATOR_KEPT_AWAKE.under_way_said_held` holds the session's own work said to go on with nothing running. A tool for the rulings: four waits in ten
  days, 3 to 12 minutes, the report's own line having woken the session each time.
- **Reopens**: the GM meeting a figure, a verdict or a state of the work that proves unlooked at; or a builder's wait on a ruling past 20 minutes (a GUESS).
- **Measurements**:
  - `measurements/results/2026-12-27T23-30-00Z/results.md`: 599 messages, 50 read whole, 35 corrections; four waits on a ruling.
