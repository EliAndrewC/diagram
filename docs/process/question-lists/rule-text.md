# The question list for a rule text

Written on 2026-12-25 (S1097), at the GM's word that the lists still missing be written now, in the form of the two he signed off on
2026-12-22, [hooks.md](hooks.md) and [measurements.md](measurements.md). He has not gone through this one. `make task-add` writes its questions
into each new task of the type, and `make decide` and the hand-in ask for the answers (S1090). The trial of the first two lists (S1092) will tune this one as well.

Rule text is any page someone will act on: a process decision, a guide, the instructions a builder or an agent reads, a checklist, the
record of the GM's rulings, and what is written in the research record without a new search ([types.md](types.md)).
These nine questions are for a **new** rule or page, a rule that is **changed**,
words that are **put right** because they no longer say what holds, and a **standing** page that is being looked at again. They go in
order: if the second answer is "not needed", the rule is not written, and the rest are not asked.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer. The rules are in
[answering.md](answering.md). No question here asks for another agent. A bar marked GUESS has not been measured.

| # | The question | New | Changed | Put right | Standing |
|---|---|---|---|---|---|
| 1 | Is it what the GM said, and does it change something he said before? | yes | yes | no | no |
| 2 | What goes wrong without these words? | yes | yes | yes | yes |
| 3 | Does one place own it, under a name that will last? | yes | no | no | yes |
| 4 | Does any other page still say something else? | yes | yes | yes | yes |
| 5 | Is each reason and figure taken from its source? | yes | yes | yes | no |
| 6 | Can its reader do what it says, and see where it stops? | yes | yes | no | yes |
| 7 | What makes it hold, and what will show that it does? | yes | yes | no | yes |
| 8 | Is it written down what was chosen, and what was turned down? | yes | yes | no | no |
| 9 | Who reads it, how often, and is it worth its length? | yes | yes | no | yes |

**A page of the research record**, corrected or written from sources we already hold, is **put right**. Answer 5 sentence by sentence,
each laid beside the words it quotes, and call a guess a guess. In answer 4, name the notes, drawing pages, pop-ups and code that say the
old thing, and the number of checks the change sets off (`make record-owed`). Finish it before the first of them is asked for.

**A process decision's own files** are judged against their format by the `process-format` agent when they are converted. Its passing
verdict, named, answers 5, 6 and 8, which its rules already ask. Where the verdict comes only after the hand-in, name the task that
will get it. Nobody is asked both.

# The questions

## 1. Is it what the GM said, and does it change something he said before?

- **SETTLED BY**: his own words, quoted, beside the rule as written; and one search of his rulings, the reviewer notes and the audit
  register: the words searched for, and what they found. If the request held several points, where each of them went. For a rule that
  does not come from him, say so, and give the search alone.
- **DEEPER WHEN**: the rule holds a number, a limit or an "only" that his words do not, or the search finds a ruling it would change. Then
  read that ruling whole. If the rule does change it, tell him that his words were read so, and why that is or is not a good idea.
- **What happened**: a remark of his about test coverage was taken as a new requirement. It undid his own standing rule and took 22%
  of the builders' building and testing time for 18 hours.
- **It would have caught**: that reading, before it became an instruction. His standing rule was on record.
- **From**: RN-001, RN-026, RN-063, RN-096, RN-206, RN-211. Answers RN-206. Answers RN-211.

## 2. What goes wrong without these words?

- **SETTLED BY**: one thing that went wrong, with its date, because the rule was missing or its words were wrong; or, for words put
  right, what a reader would do wrong by following them today. For a standing rule, or a step of a checklist, the last time it changed
  what someone did.
- **DEEPER WHEN**: nothing has gone wrong yet, or the reason it was written has since changed. Then say what it is expected to
  prevent, and what already prevents that. If nobody would act differently, leave it out, or take it out.
- **What happened**: the session filed a task for a rule that would flag large features. The GM had it withdrawn, as nobody knew
  that they were a problem. In reviews, small points of wording led to dozens or hundreds more.
- **It would have caught**: the task for certain, and the wording points that changed nothing a reader would do.
- **From**: RN-001, RN-005, RN-009, RN-013, RN-140, RN-179, RN-181, RN-212. Answers RN-140.

## 3. Does one place own it, under a name that will last?

- **SETTLED BY**: the name of the process decision that owns the rule, found with
  [placement-checklist.md](../placement-checklist.md): a standing one that takes it, or a new one. Every other page that needs the rule
  points there and does not tell it again. For a new name, one sentence on whether it would still be right if today's answer changed.
- **DEEPER WHEN**: two decisions could own it, it turns out to be two rules, or its owner has grown too large to take it. Then work
  the checklist's steps for that case, and record the answer where it says.
- **What happened**: the same reasons were being told again in many comments. The GM's example of a bad name is "the limit is 5": the
  name should say how the limit is set.
- **It would have caught**: the copies, as each was written.
- **From**: RN-014, RN-095, RN-096, RN-185. Answers RN-095.

<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.agreed_rule_carried_through -->
## 4. Does any other page still say something else?

This is asked both ways: of the pages when a rule changes, and of the rule when the way we work changes.

- **SETTLED BY**: two searches with `git grep`, for the old words and for the commands, paths and settings the rule names, and what they
  found: each place mended here, filed, or left with the reason. Finished features, dated records and the GM's own words are left as they
  are. And one line on whether the tool does what the words now say, naming the code or test looked at. For a rule agreed with the GM, the
  places are those that must now follow it: each changed, filed, or kept as an exception that he is told of, with its reason and its cost.
- **DEEPER WHEN**: two pages disagree about the rule itself, or the tool and the words do. Between two pages, his latest words win, then
  the decision that owns the rule (`docs/process/DISAGREEING_DOCUMENTS_SETTLED/`). Between the words and the tool, find out which was
  decided, and mend or file the other. Never write down what the tool does as the rule only because it does it.
- **What happened**: in ten decisions, 64 changes made in the code were missing from the record. One missing line took a builder 13.64
  minutes. A search by name alone also missed places that follow a rule without naming it.
  And the rule that tools are compiled in one place, for develop, was agreed while the coordinating session went on building its own.
- **It would have caught**: most of the 64, if asked each time the code was changed; and the session's own builds.
- **From**: RN-053, RN-204; conversion 7, conversion 9, conversion 15. Answers RN-259.

## 5. Is each reason and figure taken from its source?

- **SETTLED BY**: beside each reason and figure, the task, ruling, page or command it was taken from, with that source open while
  you write. One you worked out yourself is called a guess, and the page says so.
- **DEEPER WHEN**: a source cannot be found, or the figure is a limit people will work to. For the first, write that the reason is not
  known; do not supply one. For the second, find when it was measured and what has changed since. If it never was, call it a guess and
  say what would settle it.
- **What happened**: 59 findings in ten decisions were for this. A reader once answered confidently and wrongly from a reason written
  from memory. "10,000 to 20,000 lines" for a code package was written from memory into a task, as its goal.
- **It would have caught**: the reason and the 10,000 to 20,000 lines.
- **From**: RN-002, RN-011, RN-017, RN-061, RN-088, RN-125, RN-126, RN-207; conversion 6, conversion 10, conversion 18, verdict 4.
  Answers RN-126. Answers RN-207.

## 6. Can its reader do what it says, and see where it stops?

- **SETTLED BY**: one real, recent case, followed through the words alone, step by step, with each command it names looked up. Then one
  sentence each on what the rule does not cover, why the line is drawn there, and what to do when the rule is wrong for the case: the
  exact command or words, or that there is no way round.
- **DEEPER WHEN**: a step could not be done as written, a hook or a check would refuse it, or the case could be read two ways. Then
  mend the words, and follow a second case that lies just outside the rule.
- **What happened**: 92 findings in ten decisions were limits with no reason, ways round with no command, and settings with no value. A
  builder was refused twice before it found the form the hook wanted.
- **It would have caught**: the missing commands and values. A missing reason only if the writer asked why.
- **From**: conversion 12, conversion 13, conversion 14, sites 3.

## 7. What makes it hold, and what will show that it does?

- **SETTLED BY**: the name of the tool, checklist step or reviewer that holds the rule, or the words "kept by hand" with who has to
  remember it and when. Then the figure or event that would show it is not working, and where someone will look for it.
- **DEEPER WHEN**: it is kept by hand and has been forgotten before, or breaking it would cost others their work. Then say whether a
  tool could do the thing itself, or a check see it. If one could, that is built or filed. If not, say why the words are enough. A
  new hook or check answers its own list.
- **What happened**: the session was asked not to push to main while a batch was landing, and did it again. On 2026-11-26, 254 of the
  267 things in force had no record of whether they worked.
- **It would have caught**: the second push, probably: the rule had only the session's memory to hold it.
- **From**: RN-002, RN-013, RN-015, RN-020, RN-028, RN-029, RN-053, RN-058, RN-086, RN-098, RN-130, RN-136, RN-155. Answers RN-130.

## 8. Is it written down what was chosen, and what was turned down?

- **SETTLED BY**: the entry in the decision's `history.md`, or in the audit register: what was weighed, what was taken and why, what was
  turned down and why, and what would change our mind. "Nothing else was considered" is an answer, and the entry says so.
  For a new way of working, also what others do about the same trouble: one search of the web, or the entry of an earlier one
  (`DECISION_RECORDED_WHERE_MADE.outside_practice_dated`).
- **DEEPER WHEN**: the entry tells what was done, such as a check that was run, and not what was chosen; or an idea was measured and
  dropped. Then write the choice, or give the dropped idea its own entry with its figure and date.
- **What happened**: three ideas had been measured and dropped with no record until the GM asked. 54 findings in ten decisions were for
  this question, most of them a record that a check had been run.
- **It would have caught**: all three ideas, and the 54.
- **From**: RN-012, RN-013, RN-136; conversion 11. Answers RN-012. Answers RN-136.

## 9. Who reads it, how often, and is it worth its length?

- **SETTLED BY**: who reads the page and when, and the bytes this change adds (`wc -c`). Reasons and history go where they are read only
  when wanted. For a page read now and then, that is all.
- **DEEPER WHEN**: every session or every builder reads it, such as the root `CLAUDE.md` or `docs/instructions/builder/`; or the change
  takes it near the 20,000 bytes a page may hold. Then multiply the bytes by its readings in a week, and look for as much to take out
  or move to a page fewer people read. Do not cut a page that is seldom read only to make it shorter.
- **What happened**: one hook message appeared about 550 times in a session, and one feature's records added about 50,000 characters to
  each builder's reading. But shorter replies would have touched only 8% of the day's output, and were not taken up.
- **It would have caught**: the message and the records. It would also have shown that the shorter replies were not worth it.
- **From**: RN-018, RN-052, RN-092, RN-107, RN-134, RN-146; declined: terse-output-style. Answers RN-018. Answers RN-134.

# Tried on six past cases

This was done on paper, from the tasks' own lines, on 2026-12-25. The first two are examples [types.md](types.md) gives of this type. Its
third, 483 T29, wrote down four rules that questions 5, 6 and 8 grew from, so it is not here. No question names any of the six as its
source. But whoever wrote the list had read them before finishing it, so this shows that it can catch them, not that it would have.

| Case | What went wrong | Caught by |
|---|---|---|
| **The box that ticked elsewhere** (486 T24) | A ruling's page still said that promotion ticks a task's box, after the hand-in had taken that over. | **4** |
| **The file that could not be edited** (485 T37) | The conversion procedure told a builder to write into files that a guard protects, and did not say how. It was refused twice. | **6** |
| **The fault written down as the rule** (500 T84) | A decision was put into the new format. Where the code did something else than had been decided, the code's way was written as the rule. | **4**, going deeper |
| **Two answers to one question** (522 T31) | One page said that a changed rule gets a new name, another that it keeps its own. | **4** |
| **The command that no longer lands** (500 T64) | Two instruction pages, one of them read by every session, still named a command that had stopped ticking tasks and is refused outside the lane. | **4** |
| **The page with no room** (490 T22) | A sentence was missing from a procedure. The page stood at 19,997 of its 20,000 bytes, so it could not be added. | **9**, in part |

What the trial shows:

- **Question 4 does most of the work**, with four of the six. In at least two of those the page was right when it was written, and the way
  we work changed under it. So the question has to be asked of the task that changes the tool, and a tool that finds types by the files a task
  names may not see that such a task is Rule text as well.
- **The file that could not be edited** is caught because question 6 has one real case followed through. None of the collected questions
  under this type asks for that. It comes from the one for hooks, "can the session do what it asks?".
- **The page with no room** is caught only as it fills. Nothing here helps whoever finds it full, but to split it.
- **Questions 1, 2, 3, 5, 7 and 8 caught none of the six.** They stand on the incidents under them. The trial in real use will show whether
  they earn their place: one that never catches anything is dropped.
- **It does not show** whether someone in a hurry would answer honestly, or how long nine answers take.

# What was left out, and where it went

The two collections hold 13 questions under Rule text and 4 under other types that name it as well. All 17 are in the list, joined
where they ask nearly the same thing. Of "how large may a feature grow, and who reads its files whole?" only the second half is here; the
first stands under Task handling.

Of the 16 asked of every type, nine are here, in questions 1, 2, 5 and 7, because they have caught something in this kind of work. The
others are not repeated here, as in the list for hooks. "What do others already do?" was one of them until 2026-12-27, when question 8
took it in for a new way of working (530 T20, RN-012).
