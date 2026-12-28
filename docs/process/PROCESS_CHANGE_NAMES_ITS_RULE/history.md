## The rule of a change of documents alone is judged once it has landed (2026-12-27, S2228)

- **Weighed**: a further attempt after S2212, not enough because the rule was too loose: it took the wait off a small change and left it on
  the filing checklist, the other form with no plan review that a builder meets often. **The cause**: the review of the rule stood before
  the hand-in for every form that skips the plan review; it goes for this one too.
- **Weighed**: 8 tasks with a filing checklist were judged so on 2026-12-26 and 27, in 12 rounds, 4 of the 8 blocked at first, each for an attempt
  left out and two for "no rule" as well (observed 2026-12-27, method: a script over the `rule_rounds` rows and the task files). S1321 waited 5.8 minutes.
- **Taken**: `small_change_judged_at_first_look` holds for a change with its checklist answered, in the same run and the same shared task.
  Given up: a wrong page may be followed until that look, as after a fix made by hand.
- **Taken**: two faults of S2212's reading, met here since 7 of the 8 were a feature's tasks: a task closed in a feature still open was never kept, and
  the hand-in that closes a feature kept all its closed tasks anew. A closed task is now known in either place, and kept by the commit that closed it.
- **Rejected**: the same for wording alone and for a procedure: neither was complained of, and neither was counted.
- **Reopens**: such a change on `develop` for over a day unjudged, or a page put right after its late look that agents had followed meanwhile.

## A small change's rule: judged before its hand-in, or once it has landed (2026-12-27, S2212)

- **Weighed**: a further attempt after S1836 and S1972, not enough because 529 T03 gave small changes a review of their rule beside the limit
  those two set; after S2037, S2095 and S2117, not enough because each took rounds off that review and left the first one waited for.
  **The cause**: the limit was set on the plan review alone, and the review of the rule is another.
- **Weighed**: 42 changes of 1 to 10 code lines handed in from 2026-12-26 17:07Z to 12-27 03:01Z: all 42 were reviewed, 2.0 minutes each at the mean,
  every one for its rule and none for its plan (observed 2026-12-27, method: a script over the usage log, the review record and git).
- **Rejected**: no judgment of a small change's rule: 55 of 127 were blocked at least once. Of 38 followed in the builders' transcripts 22 wrote no code
  before the CLEAR; the other 16 did, some of it citations and merges alone, so what the review is worth in the work is not known to be small.
- **Taken**: `small_change_judged_at_first_look`, in the run that judges the fixes made by hand. 529 FR-009 has every process change judged, and
  still does. Given up: a wrong small change stands on `develop` until its task is done, as a hand fix's does.
- **Weighed**: a further attempt after S1856, not enough because other: it kept the wait for larger changes, since 34% of their verdicts blocked,
  and a new builder takes 21.9 minutes over what a change's own mends in 3.1. Its count holds here where each late block is a task of its own.
- **Taken**: so a late block that lacks a name alone files nothing, and the rest share one open task. Of 19 small changes judged since S2117, 10 were
  blocked and 4 for an attempt that asks more of the work (observed 2026-12-27, method: the `rule_rounds` rows). A fifth was blocked for
  its reasons. At 60 changes a day the wait costs 120 to 216 minutes (2.0 of review, 3.6 with the mending); one builder a day for some 16 such
  blocks about 68 (GUESS: 21.9 and 3.1 for each further one).
- **Rejected**: the row written at the hand-in: a commit put onto another tip gets a new id, so it is read from `develop`.
- **Reopens**: a small change on `develop` for over a day unjudged, or one in ten of those judged there blocked for what should have changed the work, or their shared task
  taking a builder more than 200 minutes a day.

## A fix made by hand is judged at its first look (2026-12-26, 529 T07)

- **Weighed**: when a hand fix's rule is judged, and by how many runs; and how a fix that went round `make hand-fix` is found.
- **Rejected**: a review before the landing: 529 FR-010 puts it at the first look. A run for each fix: the ones due together share one. A list of
  programs, agents' files and cards alone: the plan's reviewer found that it left out checklists and question lists.
- **Taken**: `hand_fix_judged_at_first_look` and `hand_fix_with_no_answers_listed`, one test of what shapes our process shared with
  `judged_without_a_plan_review`.
- **Reopens**: a hand fix on `develop` for over a day with no verdict (`make process-looks COUNT=1`, UNJUDGED), or a list that is mostly tools'
  commits.

## The questions and the reviewer tried on past changes (2026-12-26, 529 T04)

- **Weighed**: a further attempt after 529 T02, not enough because the rule was too loose: its `Reopens` case came true, a first attempt
  called a repeat, and the cause that S1509 left standing was not brought out.
- **Weighed**: an entry whose `Reopens` case came true makes a further attempt always, or only where the trouble is the one that entry set out to
  mend.
- **Taken**: only there, in `block_asked` and the reviewer's criterion alike. The two disagreed: a pause that outlived its cap was called a repeat of
  the task that made the pause for another trouble.
- **Weighed**: work that puts back what an earlier entry took out, for a new trouble that the entry brought.
- **Rejected**: a first attempt, as the narrower words made it: lint put back into the builders (464 T123) then passed for one.
- **Taken**: always a further attempt.
- **Taken**: the cause under the attempts, asked once there are two: S1509's answers named each attempt's own reason, and that the needless wake was
  left standing only in passing.
- **Measurements**:
  - `2026-12-26T18-18-32Z`: five repeats and two first attempts, all told apart in the last round; six false answers, all blocked.
- **Reopens**: a repeat that the page's words call a first attempt, or a first one they call a repeat, found by the reviewer or after landing.

## The cards shown to the search as they stood before the change (2026-12-26, S2010)

- **Weighed**: a further attempt after 529 T03, not enough because the rule was too loose: `own_entry_left_out` spoke of the history entry
  alone, and S2005's reviewer met the change's words on the card of `GATE_TIME_ATTRIBUTED.units_named` in the copy it was given to search.
- **Weighed**: the new words cut out of the card, or the card as it stood before the change.
- **Taken**: as it stood: `own_entry_left_out`. A line reworded has no heading to cut it by. A task's histories are taken so too, which leaves
  out what it adds to an older entry.
- **Weighed**: a landed fix's histories as they stood before its commit. **Rejected**: an attempt that landed after it would be hidden. Its
  cards are taken so all the same, at the cost of what others wrote on them since, about an hour's work at its first look.
- **Taken**: a rule that the change renames or takes out passes in the verdict, `verdict_shows_the_search`: the search now meets it.
- **Reopens**: a reviewer that names a place in its bundle, before `open-last.md`, where the change's own words told it the rule.

## The builder's page tells a small change what its rule owes (2026-12-26, S2023)

- **Weighed**: a further attempt after 529 T05, not enough because the builder's page was left as it stood: `block_asked` was in force for a
  small change, and `docs/instructions/builder/fix.md` still said two lines and nothing more, every list deleted, nothing sent to review.
- **Taken**: the page names what such a change owes by `block_asked`, `judged_without_a_plan_review` and `finished_change_recorded`, and three
  other places that said "no other list" name the exception. The rules stand as they were.
- **Rejected**: a pointer to this card alone: a builder meets each demand as a refusal, one at a time, unless its own page lists them.
- **Reopens**: a builder of a small change refused at the hand-in for a citation, an entry or a trigger that the page had told it of.

## The count's target has one row in the make index (2026-12-26, S2029)

- **Weighed**: a first attempt at a trouble that 529 T15 brought with it: `process-changes` stood in the row of `measure.mk` and under
  `process-*` in that of `process.mk`, and a flow test lacked the line `changes_counted` reads. Both were red in promotion (check-4208).
- **Taken**: `process.mk`'s row names its targets one by one, and the test answers the line. The rule stands as it was.
- **Rejected**: the target moved into `process.mk`: it measures, as the others of `measure.mk` do.
- **Reopens**: a target of `process.mk` or `measure.mk` found in two rows or in none.

## A later round judges the answers to the one before (2026-12-26, S2037)

- **Weighed**: a further attempt after S2002, 451 T25, S1839, not enough because they mended the plan check's refusals, another source of the turns
  a builder spends on its paper, and no review's rounds.
- **Weighed**: a further attempt after 451 T308, 449 T159, 236 T16, 240 T04, 253, not enough because they took what a script can find and left the
  reviewer's own rounds; after 375 amendment 11, not enough because its verdict by block is not kept of a rule judged alone; after 385 T16, not
  enough because its cap leaves why the rounds come; after S1836, not enough because 529 T03 gave small changes this review; and after 249, 251, not enough because the rule was too loose: a later round reads what changed alone in a spec review, and a plan review passes by it
  (`LATER_ROUND_READS_DIFF.mode_told_apart`). The same means is used here. **The cause**: a builder is told what its paper lacks a piece at a time.
- **Weighed**: 529 T03, which made `judged_without_a_plan_review`, brought these rounds: its bundle showed no verdict before, so each round searched
  anew. S2017 and S2026 hold other ways a verdict is lost.
- **Weighed**: of 21 reviews of seven tasks 14 were second or later, and 6 of those blocked again. Five of the six named an attempt that stood there at
  the first: S1154's rounds 2 to 5 and S1183's second. The sixth, S1177's, judged an answer newly written. Eight cleared (observed 2026-12-26, method:
  each reviewer's last message in its transcript).
- **Taken**: the verdict before is in the bundle, and a later round searches nothing. The first is told to name all that blocks.
- **Rejected**: a cap on the rounds alone: it would end them with the points unnamed, and is S2017's.
- **Rejected**: an attempt found late never blocking: one that shows the work itself wrong still does.
- **Rejected**: a sentence in the fix builder's page telling it to answer every point at once (repair r738): every fix builder would read it, and
  `make decide` tells the one whose rule was BLOCKED to mend what the verdict names.
- **Taken**: a rule that the verdict before never met is searched as on a first round.
- **Reopens**: a later round that blocks on an attempt the first could have named, or work landed that repeats one found late and only noted.

## Another task's work behind the answers voids no verdict (2026-12-26, S2054, S2026)

- **Weighed**: a further attempt after 375 amendment 11, 451 T337, 489 T90, S18, S1090 and S1227, not enough because each mended the plan
  review's comparison, and the rule judged alone has one of its own. 529 T03 brought the fault with that comparison: a plain bug.
- **Weighed**: a CLEAR under `judged_without_a_plan_review` was lost once a newer task was filed: the digest took in the blank line behind the
  answers, which the plan's last section lacks. S2023, S2045, S2047 and S2048 each cost one more review (2026-12-26).
- **Taken**: the answers digested with one blank line at their end whatever stands there, and without an archived neighbor's line.
- **Rejected**: every blank line taken off the end: each verdict in flight would have been lost at the landing.
- **Rejected**: the words compared, as a plan review does: an answer that changed by a word would pass unjudged.
- **Reopens**: a task judged again after a CLEAR whose answers did not change between.

## What the first round would find left out is told before it (2026-12-26, S2095)

- **Weighed**: a further attempt after S2037, not enough because other: it mended the rounds after the first and left the first; after 529 T05, not
  enough because nothing enforced the rule: an answer that left out what `make rule-history` prints passed `make decide`, and any reason stood for
  `none`; and after 529 T12, not enough because other: it kept the earlier attempts from the builder for what they cost at its start. **The
  cause**: what the reviewer checks by a command, the builder is not told before the review is sent.
- **Weighed**: of 90 first rounds on a rule judged alone 39 were blocked: 32 for an attempt, 12 for `none` (observed 2026-12-26, method: `jq` over
  `rule_rounds`). Of 111 attempts that the reviewers of 24 of those tasks noted, 40 stand in the part to read first and 35 in the part near
  (observed 2026-12-26, method: `make rule-history` run again for each).
- **Taken**: `block_asked` refuses answers that do not name each entry to read first; `another trouble:` before it is enough. The rest of the
  decision's entries are shown and hold nothing back: most are of other troubles.
- **Rejected**: the entries printed and nothing refused: question 2 names the command already, and was passed over.
- **Rejected**: `none` refused outright where a cited rule's file changed: 11 of the 23 first rounds on a `none` passed. **Taken**: `unnamed_refused`
  asks that the reason name the rule it was weighed against.
- **Weighed**: the entries that are near by the files' citations. **Rejected**: up to 320 for one task.
- **Reopens**: a real attempt named as another trouble to pass, or first rounds blocked as often as before for what stands in neither part.

## The first twenty changes read (2026-12-27, 529 T08)

- **Weighed**: the first twenty by when they finished, or the first twenty whose cost and whose word on what changed were both kept. **Taken**: the
  second: the 45 that finished before had no cost to read.
- **Weighed**: a first question that asks for the right checklist. **Rejected**: "the wrong checklist" is the reason of none of the 84 given.
- **Weighed**: question 6 taken out, as it changed the work of none of the 45 tasks that say. **Rejected** here: a question is dropped on the GM's
  word alone, and the looks read its answer.
- **Weighed**: the reviewer loosened, tightened or left. Its 13 blocks on the twenty were all right and none asked for other code, at 1.4M tokens
  and 4.5 minutes each. The choice is the GM's; nothing is changed here.
- **Taken**: the same reading again once a hundred changes hold a cost, by the `figure` trigger on `make process-changes`. Its reader moves
  the line, or takes the trigger out.
- **Measurements**:
  - `2026-12-27T02-03-05Z`: the first twenty process changes: what the six questions cost, the repeats and their reasons, which answers changed the
    work, and each block of the reviewer's read.
- **Reopens**: a block that the reading at a hundred finds wrong, or a repeat that it finds let through.

## What the questions cost counts the work after a hand-in (2026-12-27, 529 T17)

- **Weighed**: a further attempt after 529 T15, not enough because a plain bug: the count took a usage line's `after` for `true`, where its writer
  puts a time, so a line written after the hand-in took the place of the task's own and the six printed as 0.0. Its test wrote `true` too.
- **Taken**: `after` asked for as there or not, as the log's other two readers do, and the test's lines in the writer's form. `changes_counted`
  stands as it was.
- **Reopens**: a share that `make process-changes` prints and the usage log's lines, added by hand, do not give.

## An attempt left out that asks nothing more is named, not judged again (2026-12-27, S2117)

- **Weighed**: a further attempt after S2037 and S2095, not enough because other: S2037 made the second round shorter and kept it, and S2095 tells
  the builder of the entries to read first, while most attempts that blocked stood elsewhere. **The cause**: a second reviewer was sent to
  see that a name had been added, which a tool can see.
- **Weighed**: 529 T08 left the choice to the GM. Of the 13 blocks it read 11 were for an attempt left out, and none asked for a change to the
  code. The GM, 2026-12-27, to our question: "yes that's fine".
- **Taken**: the reviewer says of each attempt whether it asks more of the work, and `make decide` clears the rule once answer 2 names those that
  do not: `judged_without_a_plan_review`, `rule_verdicts_kept`. Given up: nobody judges the words added.
- **Rejected**: the rule cleared whatever else changed in the answers: a new rule or figure would pass unread. Answers 2 and 3 alone may change.
- **Rejected**: an attempt named after `another trouble:` taken for named: that disputes the verdict, so a reviewer judges it.
- **Rejected**: a rule judged alone settled so, and a plan review not, built first: the GM's word has no such limit, and by the kept rows S2081,
  S1455 and 529 T15 were each blocked by a plan review for this alone. **Taken**: both, the rest of the section unchanged.
- **Weighed**: 489 T90, which rejected clearing more by tool since most edits after a CLEAR changed what a section says. Here such an edit is
  still judged: the reviewer has said beforehand what is to be added, and the tool passes that alone.
- **Reopens**: an attempt marked as asking nothing more that a later task or look shows should have changed the work.

## A figure called ongoing damage is marked in its trigger (2026-12-27, 529 T18)

- **Weighed**: a further attempt after 529 T05, not enough because nothing enforced the rule: the sixth question's page said that the mark settles how
  soon a miss is worked on, and the hand-in asked for a trigger alone. 529 T08 marked five by hand and left the hand-in as it was. **The cause**: the
  answer and the trigger are written apart, and nothing compared them.
- **Taken**: `finished_change_recorded` asks for the mark where the answer names a figure. The answer is read as builders write it: one that opens
  with `None`, or whose first figure is a minor miss, names none unless another is called ongoing damage; any other names one.
- **Rejected**: a fixed form for the answer, asked at `make decide`: the answers written so far would all fail it, and a changed answer voids its
  review.
- **Rejected**: the mark asked of the very figure named: "the third" is the third as the fourth answer lists them, and S1218 lists them in another
  order than its trigger. The refusal quotes the sentence, and its writer finds the figure.
- **Taken**: the 33 older triggers whose task named such a figure and that had no mark are marked here, 34 figures (observed 2026-12-27, method: a
  script over every task file that holds the six, each answer read beside its trigger). So are 10 figures of the 8 more that had landed by the hand-in.
- **Reopens**: a mark on another figure than the answer names, or an answer reworded to `None` only to pass.

## The file on a task's rule has a folder of its own (2026-12-28, S1907, S1919)

- **Weighed**: keeping what a builder wrote in the file past the rule's own text, or refusing a handoff written to it.
- **Taken**: `confirmed_at_the_start` writes it to `l7r-task-rules/`, out of the handoffs' folder, where the cap sent builders to it and the
  next brief wrote over what they left. Why no less would do is in `BUILDER_CONTEXT_CAP`'s entry of the same day.
- **Reopens**: a handoff found in that folder.
