## The questions on a process change, on trial (2026-12-26, 529 T02)

- **Weighed**: the questions as a part of each type's list, or as one block that every tooling task carries.
- **Rejected**: in the lists: question 3 of the hooks' list asked "Have we tried this before?" and was attached to no task (529 plan D10), and a
  process change can be of any type.
- **Taken**: `block_asked`, in the form of the type lists, so that the same code writes and shows it.
- **Weighed**: in force at once, or on trial. **Taken**: on trial until 529 T05; 529 T04 replays it on past work first.
- **Weighed**: the block asked of a filing that has said `RULE=none` too. **Taken**: asked: its first question ends it, and 529 T03's reviewer
  judges that answer.
- **Taken**: `hand_fix_asked_too`, and `example_shown_twice` with S1509, which the GM called "exactly the kind of example that Feature 529 is
  all about". S1530 is pointed to and not told again.
- **Reopens**: 529 T04 showing a past repeat that the questions let by, or a first attempt they called a repeat.

## The rule asked at the plan check and not at the start, the earlier attempts given to the reviewer (2026-12-26, 529 T12)

- **Weighed**: `confirmed_at_the_start` as first built: a task that named no rule asked for one at its start, by its builder.
- **Rejected**: it was 39 of the 44 rule files of that day's first hours, 28 of the 39 for tasks filed before the field was (observed 2026-12-26,
  method: a script over `l7r-handoffs/*-rule.md` and the tree before 83e4ca022d), each a search for a rule from nothing, and no step in
  the list of builders' steps stated its cost.
- **Rejected**: the filing alone, as this was planned at first: 683 of the 694 open tooling tasks that name no rule were filed before any was
  asked (observed 2026-12-26, method: the same script over `specs/open`), so nobody would ever have asked them (the plan review of 529 T12).
- **Taken**: `unnamed_asked_at_decide`. A program's filing is still asked at its start, one with no kind too (529 FR-004).
- **Weighed**: `earlier_attempts_printed` for each builder, for each review, or for a review of work that changes or adds a rule.
- **Taken**: the last. The command is run once as the bundle is made, 1.9 to 2.6 s (measured 2026-12-26 (`time make rule-history` on two rules)).
- **Rejected**: work that only serves a rule: it decides nothing of the rule. 529 T03 weighs that again with the reviewer's own search.
- **Reopens**: a finished process change that names no rule, told of it at `make decide` and passed over.

## A process change names its rule (2026-12-25, 529 plan D2 and D4; built 2026-12-26, 529 T01)

- **Weighed**: whose rule this is, by `docs/process/placement-checklist.md`: `DECISION_RECORDED_WHERE_MADE`, `TASK_IS_ITS_OWN_FILE`,
  `TASK_APPROACH_ANSWERED`, or a decision of its own.
- **Rejected**: the first: it is about what is written when a decision is made, and its reason is that the record is lost otherwise; this
  is about what is read before. The second: it is about the form of a task's file, and any field could change with nothing here to weigh.
  The third: it asks how a task is approached, whatever the task; the block to come will stand on its page, and point here.
- **Taken**: a decision of its own.
- **Weighed**: the rule named in the title by the marker `changes`, which stood already, or in a field.
- **Rejected**: the marker alone: 4 task files held one on 2026-12-25 (529 plan D10), since only whoever thought of it wrote it.
- **Taken**: `rule_named_at_filing`, with the marker still read in a line.
- **Weighed**: whether a finished task that only serves a rule owes a history entry now.
- **Rejected**: owed now: 529 plan D5 puts that in force with the block, once the block has been tried.
- **Weighed**: what stood at the filing: a commit written into the task's file, or the commit that added the file.
- **Rejected**: a commit written in: the tasks filed before it have none, and git tells it in 0.1 to 1.7 s (measured 2026-12-26 (`time git log`
  on four tasks)).
- **Weighed**: a task moved to another feature compared from its move, or from its first filing; and a history entry known by its heading
  alone, or by its text too. The first of each was built at first.
- **Taken**: the first filing, by the map of moves, and the text (the plan review of 529 T01, 2026-12-26): each of the others could tell a
  builder that nothing had changed where something had. 273 of the 1,081 edits to histories since 2026-12-19 added no heading (observed
  2026-12-26, method: the review's `git show` of each commit).
- **Weighed**: the rule in the brief itself, or in a file it names.
- **Rejected**: in the brief: the longest kind's block is within a few lines of its cap.
- **Weighed**: the file telling the builder to run `make rule-history` too, as it was built first.
- **Rejected**: it made the command a step of every builder's with no row of its own, for which the promotion was refused (repair r729,
  2026-12-26). The questions of 529 T02 ask for the earlier attempts where the answer is used.
- **Weighed**: an entry's sources read from its whole text, or from its heading.
- **Taken**: its heading, which says what it came from.
- **Rejected**: the whole text, built first: it brought in entries by tasks they name only in passing (the figures are the run's below).
- **Measurements**:
  - `2026-12-26T06-51-51Z` - what `make rule-history` prints for `COORDINATOR_KEPT_AWAKE.woken_only_to_act`, and the task files that name a rule.
- **Reopens**: a further attempt at a rule whose earlier attempts `make rule-history` did not print, or a rule changed while its task waited
  that the brief did not tell.

## The reviewer finds the rule before it reads the answer (2026-12-26, 529 T03)

- **Weighed**: the reviewer given the rule and its history to read last (529 T12), or the rule hidden until it has searched.
- **Taken**: `reviewer_finds_the_rule_first`, `verdict_shows_the_search`: a file "to be read last" that names the rule on its first line, beside
  a task line that names it too, leaves nothing to find. A verdict without the search is refused, so that one left out shows.
- **Weighed**: a rule cited in the section's own prose, taken out too, or left. **Taken**: left: only the field and a rule after `serves`,
  `changes` or `adds` are hidden, since a section with its sources cut cannot be judged.
- **Taken**: `histories_open_to_the_reviewer`, the one exception, and `own_entry_left_out`: a builder writes its entry with its code, so most
  reviews meet it. The copy is made only where such an entry stands.
- **Weighed**: `earlier_attempts_printed` for a rule only served. **Taken**: printed too, which reverses 529 T12: the reviewer compares the rule
  it found with the one named, whichever way it is named.
- **Weighed**: which work that skips the plan review is judged: all, those that name a rule, or those whose files can change our process.
- **Rejected**: those that name a rule and those that change a card or a checklist, built first: a hook changed in ten lines and called "no
  rule" would have landed unjudged, which 529 FR-009 and FR-010 do not allow.
- **Rejected**: a list of the pages that count, built next: it left out the reviewers' criteria and the pages under `docs/process/reviews/`
  (the plan review of 529 T03, 2026-12-26).
- **Taken**: `judged_without_a_plan_review` for all that name a rule, land code or change any page but a record, so that a kind of page not
  foreseen is judged. Of 99 tooling tasks closed in a day, 5 were small changes and 15 had a filing checklist, so it is 5 to 20 agent runs a
  day (observed 2026-12-26, method: a script over the closed task files of the last 24 hours).
- **Taken**: `hand_fix_answers_kept` and `hand_fix_answered_whole`: the answers were read by nobody after the filing. The fix is judged after it
  lands, by 529 T07's run.
- **Reopens**: 529 T04 showing a reviewer that calls a known repeat a first attempt, or one that takes its rule from the section's prose.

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

## The questions in force: a filing, a plan check and a hand-in refused (2026-12-26, 529 T05)

- **Weighed**: a further attempt after 529 T01, 529 T12, not enough because nothing enforced the rule: a filing that named no rule was told so and
  passed, and `make decide` told its builder once more.
  The same reason holds of two tries older than this decision: question 3 of the hooks' list, attached to no task, and the marker `changes`,
  written by whoever thought of it. **The cause**: the asking was left to whoever did the work.
- **Rejected**: an answer asked of every task again at the hand-in: an answer mended after the review voids the verdict on its section.
- **Taken**: `unnamed_refused`, in the place of `unnamed_asked_at_decide`, and `block_asked` refused at `make decide` alone.
- **Weighed**: which answers must name something that can be looked up: all six, or some.
- **Taken**: the rule, the earlier attempts and the figures. "All three are minor misses" is a whole answer to the last.
- **Weighed**: a citation asked wherever a rule is named, or only where a file that can carry one changed.
- **Taken**: the second, in `finished_change_recorded`: a rule reworded on its card has no other file to stand in.
- **Weighed**: a closing half asked for the citation in its own files, in its build half's too, or anywhere in the tree. **Taken**: the second:
  its build half wrote the code. **Rejected**: anywhere, built first: 1,771 of the 2,029 rules on cards are cited somewhere (observed
  2026-12-26, method: the plan review's count over the `refs.json` files), so neither half would have been asked.
- **Weighed**: a rule only served owing the entry and the looks too. **Taken**: owed: 529 FR-008 and FR-012 say every process change.
- **Reopens**: `none: <why>` on work that a reviewer or a later task calls a process change, or a history entry written only to pass.

## What the changes and their reviewer's blocks came to, counted (2026-12-26, 529 T15)

- **Weighed**: a further attempt after 479 T13, not enough because other: `make reviewer-calibration` judges a whole reviewer, by its passes,
  its wording-only fixes and its overturned rounds, so it shows neither what became of a block on one criterion nor what the block cost.
- **Weighed**: the count put into that command, or beside it. **Taken**: beside it: that one compares all reviewers by one measure, and this one
  follows one criterion's blocks. `REVIEWER_CALIBRATION.one_ident` still says alone whether a reviewer is too harsh or too lenient.
- **Weighed**: the count of the changes themselves: a first attempt, which 529 T05 left aside and said so.
- **Weighed**: what the six questions took, told by the builder, or read from its transcript. **Taken**: read, `block_cost_logged`: no builder can see
  its own tokens. What the answers changed only the builder can say, so that is asked: `first_tasks_say_what_changed`.
- **Rejected**: a whole turn booked to the questions for one call of several, or for one section of a longer text.
- **Weighed**: the plan review's record read back. **Rejected**: a verdict on the same answers replaces the one before it, so a block that was
  withdrawn is gone. **Taken**: a row a verdict, `rule_verdicts_kept`, one on the whole plan among them.
- **Taken**: a repeat that its own task did not call one is told by a later entry's words, "<task> was a further attempt after <tasks>":
  `changes_counted`.
- **Weighed**: a review of several tasks at once, 39 of the 1,855 reviews on the ledger (observed 2026-12-26, method: `grep` of its rows of MODE 4,
  one a review), counted once a task, or once. **Taken**: once in the totals, so that its minutes are not told twice.
- **Weighed**: a finished task whose `rule` field is in a form refused since, 22 of 134 on 2026-12-26: left out, or read by the rules it cites.
  **Taken**: read: three of the 22 had answered the six.
- **Reopens**: a block counted as borne out whose answers changed for another reason, or a cost of the questions that is mostly turns that built
  their own page.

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
