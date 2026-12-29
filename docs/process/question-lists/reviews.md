# The question list for a review

Written on 2026-12-25 (S1099) from the questions the GM signed off on 2026-12-22, at his word that the lists not yet in use come first.
He has not read this one. `make task-add` writes its questions
into each new task of the type, and `make decide` and the hand-in ask for the answers (S1090). The trial of the first two
lists (S1092) has not run, so nothing here is tuned by it.

A review is a judgment made by an agent ([types.md](types.md)). If a program gives the answer, it is a Check. The list is for work that
changes how reviews are done, not for each piece of work that is reviewed. A task answers the questions its column marks:

- **New**: a review that did not exist.
- **Told**: a change to what a reviewer is told, what it is given to read, or the model it runs on.
- **Owed**: a change to when a review is asked for, its rounds, or how its verdict is kept.
- **Standing**: a review that is being looked at again.

They go in order: if the first answer is "not needed", the review is removed and the rest are not asked.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer. The rules are in
[answering.md](answering.md). No question here starts an agent. A bar marked GUESS has not been measured.

| # | The question | New | Told | Owed | Standing |
|---|---|---|---|---|---|
| 1 | Is it needed, and does it take an agent? | yes | no | no | yes |
| 2 | Have we tried this before, or has the GM ruled on it? | yes | yes | yes | no |
| 3 | Is it asked for at the right time, and only for what the change could affect? | yes | no | yes | yes |
| 4 | Can the reviewer see what would show the mistake, without its being buried? | yes | yes | no | yes |
| 5 | Would it catch the mistakes we know of, and say the same thing twice? | yes | yes | no | no |
| 6 | Does it pass everything, fault everything, or fault what harms nothing? | no | yes | no | yes |
| 7 | How does it end, and is its verdict found again? | yes | no | yes | no |
| 8 | What does it cost, and how much is read again each time? | yes | yes | yes | yes |
| 9 | Does each point rest on evidence that someone else gathered? | yes | yes | no | yes |
| 10 | What will show whether it works, and when do we look? | yes | yes | yes | yes |

Two commands answer several of these from the reviews on record: `make review-yield SINCE=<date>`, how often each review found something
and what became of it, and `make reviewer-calibration`, how often each passes work and how it fared in disputes.

# The questions

## 1. Is it needed, and does it take an agent?

- **SETTLED BY**: one mistake that did harm and that this review would find, with where it is recorded; and one sentence on why no
  program, and no other review, finds it. For a standing review, also its row of `make review-yield` for the last 30 days.
- **DEEPER WHEN**: no such mistake can be named, something else judges the same work, or the row shows few findings that were acted on.
  Then read its last ten findings and say what each changed. If they changed nothing that matters, it is judged on what it costs.
- **What happened**: writing one process decision took 3.7 of 50.5 minutes. The plan reviews and the hand-in took 6.6, though other
  checks were the ones that judged it.
- **It would have caught**: the plan review of that kind of task, which another review already covered.
- **From**: RN-001, RN-009, RN-032, RN-086, RN-098, RN-179, RN-181, RN-189, RN-212. Answers RN-212.

## 2. Have we tried this before, or has the GM ruled on it?

- **SETTLED BY**: one search of his rulings, the reviewer notes and the audit register: the words searched for, and what they found.
- **DEEPER WHEN**: the search finds a ruling on it, or something like it that was turned down or taken back. Then read that entry whole
  and say what is different now. If nothing is, stop and do not build it.
- **What happened**: a cheaper model was tried for the check on what reaches the GM. It read 2.7 times as much, took 2.7 times as
  long, and cut a question he had answered.
- **It would have caught**: a second try of the same thing. Its record says what would have to change first.
- **From**: RN-010, RN-029, RN-063; declined: escalation-sonnet, escalation-narrow-bundle.

## 3. Is it asked for at the right time, and only for what the change could affect?

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds -->
- **THE GM'S BARS**: where its finds are counted, they settle whether it stays, and he is told and not asked: serious faults in 5% of its runs keep it for that
  sort of work, or edge cases in 20%; under both it goes.
- **SETTLED BY**: one sentence on what harm is done if the next stage finds the fault instead; and three recent times it was asked for,
  each with the part of the change that it could have judged differently. For a new review, three recent changes that would have
  asked for it.
- **DEEPER WHEN**: a later stage would find the fault with no harm to anyone else's work, one of the three could not have changed the
  answer, or the review faulted text the change did not write. Then count a week of them by the kind and size of the change, and say
  which kinds should not ask for it.
- **What happened**: a tool wrote one document out again, and 147 claims were sent back to be checked. The plan review blocked 40% of
  large changes and 9% of small ones. Where no code landed, it blocked 4 of 73 and changed only text.
- **It would have caught**: the reviews of work without code, from the first week's count.
- **From**: RN-009, RN-010, RN-047, RN-048, RN-051, RN-104, RN-105, RN-106, RN-127, RN-129, RN-157, RN-164, RN-167, RN-174, RN-175,
  RN-210, RN-212, RN-213; declined: first-attempt-lint-cover-reds; reversed: review-tier; conversion 1, conversion 2. Answers RN-127.
  Answers RN-212.

## 4. Can the reviewer see what would show the mistake, without its being buried?

- **SETTLED BY**: one real set of what the reviewer is given, opened and read: each file it should hold is there and not empty, how long
  the whole is, and, for one mistake it should find, the line that shows it.
- **DEEPER WHEN**: that line is missing; it is there only as a path the reviewer cannot open; or the change gives it less to read. Then
  do the same for three past mistakes, and make the tool that gathers the files say so when it finds nothing to put in one.
- **What happened**: a faulty trial passed review twice. The reviewer could not open its figures and never asked if they could be
  compared. Another review, of changed text, never showed 18 new references.
- **It would have caught**: the figures that could not be opened, and the 18 references if one was in the set that was read.
- **From**: RN-037, RN-040, RN-041; declined: escalation-narrow-bundle; conversion 19, sites 1, sites 2. Answers RN-037. Answers RN-040.

## 5. Would it catch the mistakes we know of, and say the same thing twice?

- **SETTLED BY**: three past mistakes of the kind it is for, at least one of which no part of it was written from. For each, the sentence
  in its instructions that asks for it. This is done on paper.
- **DEEPER WHEN**: one of the three has no such sentence, or the reviewer moves to a cheaper model or is given less to read. A missing
  sentence is written for the whole kind of mistake, not for the one case. A cheaper model or a shorter reading waits for a trial on
  recorded cases, three runs each way (`scripts/gates/karo-gate.sh measure model-trial`, as `docs/process/feature-work/part-2.md` asks;
  a script of your own starts one run of a case, and the others once it has begun to answer): that is a measurement of its own, and is filed as one. So is a third: a review built or changed because a mistake got past the reviews
  is shown that mistake as it stood, in a clone at the commit before it, and must find it. Where that kind of mistake has come back after
  an earlier change, it is shown one more that nobody wrote the change from, since a review can be fitted to the cases it was made for.
- **What happened**: the check on what reaches the GM, run again on the same drafts, agreed with its own earlier rulings 53% of the time.
  Given less to read, it missed three things it had caught before. And the plan review passed the lint trial twice (462 T579), though it
  compared minutes that were not alike. No check has been tried on that trial since.
- **It would have caught**: the shorter reading, which was in fact tried first and turned down. And whether any later change to the plan
  review would stop the lint trial.
- **From**: RN-041, RN-128, RN-184, RN-206; declined: escalation-sonnet, escalation-narrow-bundle. Answers RN-041.

## 6. Does it pass everything, fault everything, or fault what harms nothing?

- **SETTLED BY**: its row of `make reviewer-calibration`, and its last five findings, each with what would have gone wrong had it been let
  through. A reviewer with no row there: its last ten replies, how many passed, and the same for five findings.
- **DEEPER WHEN**: it has passed all or none of its last twenty (GUESS), or two of the five would have harmed nothing. Then read twenty
  findings and sort them by the harm each prevented. The kinds that prevented none are taken out of its instructions, or are noted
  and do not block.
- **What happened**: of 26 reviews that blocked, 12 were about edge cases and only 3 would have changed anyone else's work. Small wording
  points have led to dozens or hundreds more.
- **It would have caught**: the edge cases, once five findings had been read with that question in mind.
- **From**: RN-001, RN-005, RN-028, RN-048, RN-075, RN-076, RN-100, RN-106, RN-110. Answers RN-048. Answers RN-128.

## 7. How does it end, and is its verdict found again?

- **SETTLED BY**: four things, each with the place that says so: the most rounds it may run, who makes the edits, who settles a dispute,
  and what becomes of a finding nobody settled. Then where the verdict is kept, and the name of a test that whatever asks for the
  review finds it there.
- **DEEPER WHEN**: one of these has no answer, or a recent piece of work went past its second round. Then read that one, and count how many
  of the later findings were on text an earlier fix had written, and how many on text the reviewer had already read.
- **What happened**: in one third round, 9 of 13 findings fell on text the earlier fixes had written. In a trial, 27 of 31 late findings
  were on text already read.
- **It would have caught**: the rounds that ran on until a limit and an arbiter were added by trial and error.
- **From**: RN-013, RN-100; conversion 8, conversion 16, conversion 17, verdict 1, verdict 2, verdict 8. Answers RN-013.

## 8. What does it cost, and how much is read again each time?

- **SETTLED BY**: the minutes and tokens of a usual run (`make review-cost AGENT=<agent id>`) and how many runs there were in a week; one
  sentence on what waits while it runs; and what a second round, or the next review of the same work, reads that was read before. For
  text every run is given, whether the part that never changes comes first.
- **DEEPER WHEN**: work waits for it, and it usually runs for more than five minutes (GUESS) or a second round starts from nothing. Then
  time one run in two parts, the reading and the judging, and say whether the same agent could go on, or be given the change alone.
- **What happened**: four rounds took about 45 minutes. Each used two new agents, and each agent read everything again.
- **It would have caught**: the new agents, at the second round.
- **From**: RN-006, RN-007, RN-071, RN-082, RN-111, RN-187; conversion 3. Answers RN-082.

## 9. Does each point rest on evidence that someone else gathered?

- **SETTLED BY**: two recent verdicts, or for a new review the form its verdict must take: for each point, the file, line or figure it
  names, and who produced that figure.
- **DEEPER WHEN**: a point passes with nothing named, or rests on a figure that only the author vouches for or that the judge worked out
  alone. Then the form is changed so that such a point cannot be written, and the figure comes from a command or from someone who
  does not judge.
- **What happened**: no incident. The GM fears a reviewer that says "yeah that's fine", and it was agreed that one agent measures and
  another judges.
- **It would have caught**: nothing we know of.
- **From**: RN-099, RN-100, RN-184.

## 10. What will show whether it works, and when do we look?

- **SETTLED BY**: its entry in the audit register: the figure as it is today, the figure that would mean "take it out" or "put it back", and
  the date someone looks. For a standing review, what was found the last time.
- **DEEPER WHEN**: that date has passed, or nobody has ever looked. Then take the figure again with the entry's own command. If it has
  none, that is a task of its own and is filed.
- **What happened**: on 2026-11-26, 254 of the 267 things in force had no record of whether they worked.
- **It would have caught**: whichever of those were reviews.
- **From**: RN-001, RN-002, RN-013, RN-015, RN-020, RN-029, RN-136.

# Tried on five past cases

This was done on paper, from the records, on 2026-12-25. All five are times a review, or the work around one, went wrong. The first two
are where questions 4 and 8 come from, so they prove little. The next two are examples [types.md](types.md) gives of review work, and
the last was found in the closed tasks. No collected question was written from those three.

| Case | What went wrong | Caught by |
|---|---|---|
| **The faulty trial** (RN-037) | Two figures of different kinds were compared, and the plan passed review twice. | **4** |
| **The drafter that began again** (477 T390) | Each round of a spec's review used a new agent to make the edits. It took about 4 minutes, nearly half of it before the first edit. | **8** |
| **The empty file** (474 T14) | A plan named two decisions. The file meant to give the reviewer their text came empty. | **4** |
| **The fix that waited for the GM** (477 T502) | The check on what reaches him let through a question about a fix that had to be made anyway. Landing stood still for about two hours. | **none** |
| **The review asked for twice** (464 T93) | A tool's new wording hid the note that a review had been sent. After a restart the session would have been held for the whole review again. It was found before it landed. | **none** at first, now **7** |

What the trial shows:

- **Of the three that count, one was caught cleanly**: the empty file, if the set that was opened came from a plan that names decisions.
- **The review asked for twice showed a gap.** Question 7 asked how a review ends, and not whether its verdict is found again. The
  last part of its cheap look was added with this case in mind, so that it now catches it proves nothing.
- **The fix that waited is not caught.** The check's instructions did not mention such a fix, and nobody had seen that mistake before.
  Question 5 asks only about mistakes we know. It is one of them now.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long the answers take. That needs real use.

# What was left out, and where it went

The two collections hold 12 questions under Review and 9 under other types that name Review as well. Of these 21, 18 are in the list,
joined where they ask nearly the same thing. Three are not:

- **Does filing a feature earn its time?** and **Does the task's line already settle the design?** These are about filing a task or a
  feature, and stand under Task handling.
- **Are the two figures the same kind of thing?** This is about a figure, and [measurements.md](measurements.md) asks it. What it means
  for a reviewer is in question 4.

Of the questions asked of every type, 1, 2, 8 and 10 carry the ones a review most needs. The others, such as "is it what was asked
for?", are not repeated here.
