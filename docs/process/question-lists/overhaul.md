# The question list for an overhaul

The GM signed this list off on 2026-12-22 (495 T43; written by 500 T37). No tool reads it yet.

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase -->
<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout -->
An overhaul is one change made many times over, too costly to redo if it turns out wrong
([shapes.md](shapes.md)). It goes through four phases, and a phase's questions are answered **once, for the
feature**, at the gate where that phase ends. A task answers only what the last section adds to it.

As in the other lists, **SETTLED BY** is the cheap look that answers a question in the common case, and **DEEPER WHEN** says what
sends you further and how far. A bar marked GUESS has not been measured.

Almost everything here comes from one overhaul, the rewriting of about 100 process decisions into a new format. After a first
round of ten conversions, it has had 14 more trials, and each of the 14 needed a fix to the way conversions are done.

| # | The question | Asked at the end of |
|---|---|---|
| 1 | Should it be done to all of them, and what will it cost? | design |
| 2 | What counts as a fault, and when do the trials stop? | design |
| 3 | Has the GM seen one finished example and said yes to it? | reference change |
| 4 | Have the tools been run over every remaining piece at once? | reference change |
| 5 | Did the trials run the way the rollout will? | trials |
| 6 | Was each fault fixed at its cause, and was the fix working before the next trial? | trials |
| 7 | Are the trials getting cheaper and their faults milder? | trials |
| 8 | Has the stopping rule been met, and has the GM said go? | trials |
| 9 | What will stop the rollout, and how much would then be redone? | rollout, before it starts |
| 10 | Is the old form gone everywhere? | rollout |

# Design: how it will work, and what it builds towards

## 1. Should it be done to all of them, and what will it cost?

- **SETTLED BY**: how many pieces there are, one sentence on what gets better when all are done, and the cost of one times the
  number. Before the first trial that cost is a guess and says so. After each trial it is worked out again.
- **DEEPER WHEN**: the total is more than the GM has agreed to, or some pieces gain nothing. Then sort the pieces: do now, do when
  next touched, leave as they are.
- **What happened**: on 20 December 88 decisions were left. The trials with a full record took between 6.6 and 16.4 million tokens
  each, so the rest would come to somewhere between 580 million and 1.4 billion.
- **From**: RN-227; the trials' figures.

## 2. What counts as a fault, and when do the trials stop?

- **SETTLED BY**: two or three sentences written before the first trial and agreed with the GM. They sort what a trial can find
  into three: a fault in the procedure, a general fault every piece would meet, and a fault in the piece itself. The first two
  count against the trial. The third is the trial doing its job.
- **DEEPER WHEN**: a finding fits none of the three. Then settle that one with the GM, and go back over the earlier trials.
- **What happened**: the session counted faults in the decision itself as failures of the trial. The GM corrected it after trial
  12, and trials 8 to 12 had to be judged again. The stopping point moved from five trials to ten, fifteen, twenty and then no
  limit at all.
- **From**: RN-227; the GM's "what counts as a procedure fix". Answers RN-227.

# Reference change: one, done and checked

## 3. Has the GM seen one finished example and said yes to it?

- **ASKED ONLY WHERE** the result is a matter of taste or has to read well to him, as a page's form does. Where a build, a test or a count can
  say that the example is right, name that check and its result, and go on (the GM, 2026-12-28).
- **SETTLED BY**: the example, and the date and words of his yes.
- **DEEPER WHEN**: the form changes after that. Then show him the change, and list the pieces already done that now have to be
  done again.
- **What happened**: the new format was tried on one decision first, for him to look at, in a feature opened for that.
- **From**: 483; the GM's "do a reference change and then make sure that that is good".

## 4. Have the tools been run over every remaining piece at once?

- **SETTLED BY**: one script that runs the tools that already exist over every piece in a throwaway copy, and prints counts and
  one example of each fault. No agent reads the pieces.
- **DEEPER WHEN**: it finds a fault. Then fix that before the first trial. What the script cannot reach is written down, because
  the trials will have to find it.
- **What happened**: this was done only after trial 11. In about 35 minutes it found three new faults that would have stopped 13
  decisions, and showed that two already known would reach up to 69 and 9. It did not run the closing steps, and faults in those
  went on being found one trial at a time.
- **From**: 495 T87. Answers RN-227.

# Trials: one at a time, each one improving the procedure

## 5. Did the trials run the way the rollout will?

- **SETTLED BY**: one line for each trial: which kind of piece, how large, and in what kind of working copy and by which steps it
  was run. Beside them, one line on how the rollout will run.
- **DEEPER WHEN**: a kind of piece, or a way of working the rollout will use, has not been tried. Then the next trial is that one.
- **What happened**: trial 10 was the first in one of the light working copies, where nothing can be compiled. It met a fault
  every conversion there would have met, and trial 11 met another.
- **From**: 495 T71, 497 T73.

## 6. Was each fault fixed at its cause, and was the fix working before the next trial?

- **SETTLED BY**: for each fault, its cause in one sentence, the other places with the same cause, and the test that covers them
  all. Then the place the fix has to reach before a trial uses it, and that it is there.
- **DEEPER WHEN**: a fault comes back after its fix. Then the next trial waits, and the cause is looked for again from the start,
  with every earlier case of it side by side.
- **What happened**: one check refused correct work and was fixed eight times, for one case each time. Trial 14 stopped where
  trial 13 had, because the fix had not reached the tool the trial ran.
- **From**: RN-229; 500 T31, T35. Answers RN-229.

## 7. Are the trials getting cheaper and their faults milder?

- **SETTLED BY**: one table with a line for each trial: minutes, tokens, the size of the piece, the faults that count, how bad
  each was, and which had been seen before.
- **DEEPER WHEN**: three trials in a row (GUESS) show no improvement, or a trial cost far more than the size of its piece
  explains. Then stop and ask whether something earlier is wrong: the design, the example, or the tools everything runs on. That
  is one reading of the table and the faults' causes, not a new review of each trial.
- **What happened**: after 14 trials the GM asked whether that many was normal, and there was no such table to answer him with. It
  had to be made that day. It showed 52 fixes, most of them to tools that all our work uses.
- **From**: RN-227, RN-230. Answers RN-227.

## 8. Has the stopping rule been met, and has the GM said go?

- **SETTLED BY**: the trials that meet the rule, by number, and, where question 3 was asked of him, his words. For the conversions the rule is three in a row that
  need no fix to the procedure or to anything general, and then he is asked.
- **DEEPER WHEN**: a trial's result is in doubt. Then it does not count, and another is run.
- **What happened**: loosening the rule was proposed after trial 14, and he declined. A fault that wastes time in many conversions
  is worth fixing first, even when the conversions come out right.
- **From**: RN-229; the GM's "one at a time until three clean in a row, then ask".

# Rollout: the rest of them

No rollout has been run under these questions yet, so these two are mostly judgment and not experience.

## 9. What will stop the rollout, and how much would then be redone?

- **SETTLED BY**: the size of the first batch, the kind of fault that stops everything, and who looks after each batch. The first
  batch is small enough that redoing all of it would be bearable.
- **DEEPER WHEN**: a batch meets a fault the trials did not. Then stop, fix it as in question 6, and check the pieces already done
  for that one fault.
- **What happened**: nothing yet.
- **From**: RN-227, RN-228: measure twice where a wrong guess is repeated a hundred times. Answers RN-228.

## 10. Is the old form gone everywhere?

- **SETTLED BY**: one count, by a tool, of the pieces still in the old form, and of what still looks for it.
- **DEEPER WHEN**: the count is not zero. Then each one left is done, or is named with the reason it stays. When it is zero, the
  tools that served the old form are deleted.
- **What happened**: the port to Rust set out to list the Python files left at the end of each of its phases, and again at the
  close.
- **From**: 449's specification. Answers RN-259.

# What a phase adds to each of its tasks

These come after the questions of the task's own types.

| Phase | Added to each task |
|---|---|
| Design, reference change | nothing |
| Trials, the trial itself | Which of its faults count against it, by the three kinds in question 2? |
| Trials, a fix between two trials | Is the cause fixed, or only the case we saw? Has the fix reached the place the next trial will use? |
| Rollout | Did this one meet anything the trials did not? If so, who was told to stop? |

# What this draft does not show

- **It has not been tried on another overhaul.** A test on the conversions would prove nothing, as the questions were written from
  them. The port to Rust, now counted as a changeover, is the nearest thing to try it on: it did its map
  engine on a pilot first.
- **Whether 14 trials is too many.** Questions 4 and 6 would likely have saved some. We cannot say how many.
- **An overhaul can spread over several features.** This one runs through seven, some of which also hold tasks of other kinds. The
  answers have to move with the work, or each new feature will be asked again.
