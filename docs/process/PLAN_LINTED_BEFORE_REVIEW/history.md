## "Performance work?" answered no of a measurement (2026-11-27, 451 T410)

- **Weighed**: the template's prompt reworded alone, against a refusal of the no as well.
- **Rejected**: leaving the no to the review: three plan reviews lost a round to it in two days, and two more were headed off by the
  session's brief.
- **Taken**: `measurement_is_perf`, its price accepted: a true no that uses the word is refused, and told to say it otherwise.
- **Reopens**: the rule that measuring counts as performance work withdrawn (451's FR-013).

## An open task with no section (2026-12-09, 477 T310; 2026-12-13, 483 T60)

- **Weighed**: an Approach block owed by every open task of the plan, against by those whose section is written.
- **Rejected**: every open task: tasks are filed with no section past review tier `builder`, and 20 of them refused each builder's
  review once reviews were asked of builders again.
- **Rejected**: the review tier a task was briefed at as the test: its section says as much, with no second reader of the pool log.
- **Rejected**: a task whose procedure replaces the plan review: it writes no block, and one with a repair's section was refused
  (483 T60's plan section, "Fixed in passing", and commit 2bae6ded9d; its task line does not record it).
- **Taken**: `block_owed` as it stands.
- **Reopens**: a section reviewed with no Approach block.

## Split records: where a finding stands, and where his words do (2026-12-09, 477 T331 and T294)

- **Weighed**: the plan and the request read as one text, against each finding named by the part that holds it.
- **Rejected**: the line in the joined text: `make decide` named a line of `plan.md` that held something else.
- **Taken**: the part's file and line in `all_at_once`; a split request's parts in `gm_words_held` and `task_line_held`.
- **Reopens**: a finding placed where its words are not.

## Whose decision the lint is (2026-12-12, 483 T42)

- **Weighed**: a home in `PLAN_REVIEWED_BEFORE_TICK`, in `SPEC_LINTED_BEFORE_REVIEW`, one of its own for the lint and another for the
  deferral form, or one for both.
- **Rejected**: the first: that decision holds the tick and the push on a review's verdict, and 483 T40 ruled the lint out of it.
- **Rejected**: the second: it is the GM's ruling on specs.
- **Rejected**: two: the deferral form is one of the lint's findings, refused in the same run.
- **Taken**: this ident.
- **Reopens**: the spec's lint and the plan's becoming one tool.

## A deferral to another feature's task (2026-12-17, 489 T22)

- **Weighed**: ids of the plan's own feature alone, against an id written with its feature's number.
- **Rejected**: the own feature alone: each deferral to a successor's task spent the escape (477 T751).
- **Rejected**: a closed feature's tasks read too: no live work reads them (489's FR-008).
- **Taken**: the numbered id in `deferral_formed` and `deferral_open`.
- **Reopens**: a deferral refused whose task is open where it names it.

## The label, and where the code falls short of the text (2026-12-19, 495 T52)

- **Weighed**: `CONVENTION`, given by 483 T42 because no figure stands behind the rules, against `RULED`; and each fault found brought
  into the text, against filed.
- **Rejected**: `CONVENTION`: the GM approved the lint in 385's, 430's, 449's and 451's `request.md`, as the entries above name.
- **Rejected**: the escape's keeping described as one day long: it would refuse a settled section for the day its reason was logged.
- **Taken**: `RULED`; `escape_kept` stands and the code is to follow it (495 T53); whether `deferral_formed` takes a follow-up no task
  waits on is put to 495 T54.
- **Reopens**: 495 T54 finding that the order is needed.

## Where the code and the text disagreed at the close-out (495 T52, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `lint.rs` (495 T56): gm_quotes drops a later occurrence of the same quoted words. `has_label` in `lint.rs` (495 T56): line 51 asks only for the word `measured`, a date and any `(` anywhere in the sentence. `render` in `lint.rs` (495 T56): line 638 prefixes every finding with `place(f.start)`, and a TaskLine finding carries start 0, so a fault in tasks.md is printed at the plan section's heading line. `unlabeled_count` in `lint.rs` (495 T56): COUNT puts `(?<![\w-])` before one number word and only whitespace after it, so a hyphenated number is never read. `unlabeled_figure` in `lint.rs` (495 T56): the heading filter's APPROACH_BLOCK matches one task id only, so item 4 under a bundle's `### T01, T02 Approach` is skipped. `deferral.rs` (495 T57): FIXED and not_deferred also pass any item holding "before its tick", "before its landing" or "before T`<own>` lands". `class_unlabeled` in `deferral.rs` (495 T57): CLASS matches `each of the` before any word. `lacks_red_exit` in `task_add.rs` (495 T58): line 151 looks for `make arbiter-ask` alone, and only on item 6's first line.
- **Taken**: the text stands and the code is to follow, filed as 495 T56, 495 T57, 495 T58.
- **Rejected**: the text brought to the code: it would accept what the faults do: a misquotation written twice is named at its first place only, so an author who corrects it there is refused again on the next run; a wrong write passes - "the run of 2026-12-01 measured 40 s (slower than before)" states no method and reaches its review; the author is pointed at a plan.md line for a tasks.md fault, the words after it naming tasks.md with no line; a wrong write passes - "twenty-five files" with no label reaches its review; a wrong write passes - a bundle's item 4 holding a bare number, or a figure under an `observed` label, reaches its review; a wrong write passes - an item that only mentions "before its landing" is left with no reason, filed task or order; good work is refused - an item saying "each of the tests" is asked for a method line it does not owe; make task-add warns of a missing red exit on a section that make decide and make plan-delta pass.
- **Reopens**: reviews that pass a figure labeled with the word `measured` and a date and no method, or a hyphenated number refused
  that counts nothing (495 T56); a deferral done before its own landing that needs no filed task (495 T57); a red exit through
  `make budget-change` that a review blocks (495 T58).

## Where the code and the text disagreed at the close-out (495 T52, drift run 2)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `lint.rs` (495 T59): new, beside the filed repeat-quote fault, which still stands at line 244: gm_quotes counts the quote marks before "the GM" on its own line only. `unlabeled_count` in `lint.rs` (495 T59): new, beside the filed hyphenated-number fault, which still stands: COUNT allows only whitespace between the number and its noun, so a count with an adjective between them is never read. `unlabeled_figure` in `lint.rs` (495 T59): new, beside the filed bundle-heading fault, which still stands: BARE_FIGURE ends in `(?![\w-])`, so an integer joined to a letter or a hyphen is not read in item 4. `unlabeled_unit_figure` in `lint.rs` (495 T59): MULTIPLE_RULE strips any multiple after a bare "to" as a rule's limit.
- **Taken**: the text stands and the code is to follow, filed as 495 T59.
- **Rejected**: the text brought to the code: it would accept what the faults do: good work is refused - the wrapped quotation's closing mark is read as an opening one, and the author's own words up to the next mark are reported as a misquotation of the GM, with no escape; a wrong write passes - "183 changed lines" or "25 failing tests" with no label reaches its review; a wrong write passes - item 4 saying "30s" or "a 10-minute run" under an `observed` label, or a bare "70k" with no label, reaches its review; a wrong write passes - "the run rose to 704x its budget" with no label reaches its review.
- **Reopens**: a number joined to a hyphen or a letter refused in item 4 that names a thing and measures none, or a multiple after
  "to" refused that is a rule's limit.

## An open decision with its sketch (2026-12-22, 503 T44)

- **Weighed**: a rule of a guide on the maps, against a rule beside the form a deferral takes.
- **Taken**: `open_decision_sketched`, joined here because `deferral_formed` already asks why a thing is left and where it is filed.
- **Reopens**: a follow-up that had to work out again what the sketch should have said.

## 2026-12-25: a block with no item 6 is not asked for its red exit (S1103)

- **Weighed**: item 6 asked by this lint of every block, against by the approach gate of the work that owes it.
- **Taken**: `red_exit_routed` reads an item 6 where one is written. Tooling work is no longer asked the item
  (`TASK_APPROACH_ANSWERED.checklist_by_domain`).
- **Reopens**: a tooling task set down on its author's own word that it cannot be done.

## 2026-12-25: a small change's figures owe no label (S1839)

- **Weighed**: the label asked of every section, against none where the change is under ten code lines and its reviewer reads the diff.
- **Taken**: `small_change_unlabeled`. Of 689 refusals by `make decide` in 23 hours, 454 name a count with no label and 242 a figure
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-25/s1831-small-change/results.md`).
- **Reopens**: a small change decided on a figure that was wrong and that a label would have shown to be a guess.

## 2026-12-26: a task another builder holds is not built here (S151)

- **Weighed**: the line refused at `make decide`, against said there and let through.
- **Taken**: `built_here_stands` refuses it: 527 T77's builder worked on for about 20 minutes and built the whole a second time.
  A builder caught so all the same ends by `make builder-done ALREADY_BUILT=`, which frees its tree where `staging` holds the box ticked.
- **Reopens**: a line refused for a tree whose builder is gone.

## A task built inside a section that owes no review: refused, or closed with it (2026-12-26, S152)

- **Weighed**: a `Built here:` line honored under a CLEAR verdict alone, against under a section that owes no plan review too.
- **Rejected**: the CLEAR alone: a filing checklist, a small change and wording alone never get one, so 494 T12's measurement could not
  close 494 T13, which its record answers, and the session closed T13 by hand.
- **Taken**: `built_here_stands`, the host read as its own tick reads it (S152). 494 T79 had taken this for the checklist and left it
  unbuilt (S58), which this closes.
- **Reopens**: a task closed inside such a section whose work turns out not to be there.

## 2026-12-26: a label said once for its section (S2002)

- **Weighed**: the label in each figure's own sentence, against one line that labels the section's. Of the 757 paper turns of 68 tasks, `make
  decide` took 242, and 111 of those were refused; 64 of the refusals held a figure or a count with no label, 28 nothing else (measured
  2026-12-26 (the builders' transcripts of the look of 2026-12-26T16:38Z, by turn)). Sections were refused again for the same finding.
- **Weighed**: the two attempts before. 451 T25 told every finding in one run and S1839 freed small changes; neither changed the unit, a label
  a sentence, nor told the rule before the refusal. The spec's lint went the other way, to the clause
  (`SPEC_LINTED_BEFORE_REVIEW`, 2026-11-28), where one figure's label had passed its neighbors unmeant; the line here is written to cover all.
- **Rejected**: a count left to the review: that lost whole rounds (449 T159). A label sought in the same paragraph: a section of answers has
  a paragraph a question.
- **Rejected**: a decision's label on the line: `GUESS` said once would pass a section that measured nothing.
- **Taken**: `section_labeled_once`; the refusal names the line, and `make plan-section` tells it before the section is written.
- **Reopens**: a plan review returned because the line's method was not the one behind a figure.

## 2026-12-28: one refusal says all it can, and the label's refusal stays (S2281, `all_at_once`)

- **Weighed**: a further attempt after 451 T25, not enough because of another thing: it joined the lint's findings, and the check on a process
  rule, built later (529 T05, S2095), stopped at its first fault inside. Its `Reopens` came true: of 189 runs refused right after a refused
  one, 77 were told a later stage of that check. 477 T331, on where a finding stands, is another trouble.
- **Weighed**: an unlabeled figure told and let through. Refusals for labels alone were 84 of 824 runs before S2002 and 3 of 1,738 since
  (`measurements/2026-12-28/s2281-decide-refusals/results.md`).
- **Rejected**: letting it through: its reviewer returns an unlabeled figure unread, so a dispatch would be lost where a rerun of 15 seconds is.
- **Taken**: the rule, the six questions and the entries to read are told in one refusal. A `rule` field written in quotes is read as its value.
- **Reopens**: a second refusal for what the first could have told, or label-only refusals again above 1 in 50 runs (a GUESS).

## 2026-12-28: a task filed with its finding may be built inside another (S2576, `built_here_stands`)

- **Weighed**: a further attempt after 451 T307, not enough because the rule was too loose: it called a section filled in where it is no
  template, and its `Reopens` came true in S2538. A look of the watchdog files its finding under the task's heading with no template, so
  `Built here: S2542` was refused, and its builder deleted the finding by hand. S151 and S152 are about who holds a task and what a host owes.
- **Weighed**: the filers writing a template under their finding; the finding moved to the header; or text unchanged since its filing read as nobody's work.
- **Taken**: the last, asked by `make decide`, the tick, the hand-in's `ALSO=` and the withdrawal in one place (`plan/filed.rs`), which the
  withdrawal alone had (S2094). Of the 125 open standalone tasks filed so, 124 still say what their filing wrote. The finding stays in the closed file.
  Of the 8 lines on record as refused so, 5 named such a task, four of them filed by hand with a section already written.
- **Rejected**: a template under the finding: the section would still be more than the template, and the open ones would stay refused.
- **Rejected**: the finding in the header: a builder reads it where the section stands.
- **Reopens**: a `Built here:` line refused for a task nobody has worked on, or a section worked on closed inside a host unread.
- **Measurements**:
  - `measurements/2026-12-28/s2576-built-here/` - each `Built here:` line refused so, and what the named task's section was

## 2026-12-28: the section is not made to ask what its work leaves as it is (S131)

- **Weighed**: one more line in the section `make task-add` writes, `**Left as it is?**`: each case left out, with why or its open task. 30 of
  the 40 blocks that 494 T14 read by hand were for a case left out or an exemption too wide. A first attempt at it: 451 T17 gave a form to
  defects put off, 5 of the 40.
- **Rejected**: the line, built and refused by its reader before `develop` had it (`BUILDER_STEP_WEIGHED.row_judged`,
  builder-step-check-2026-12-28T182323Z). Every reviewed section pays for it, and by the reader's GUESS 16 to 48 minutes a day, not the 4 its
  row said, which left out the thinking. The plan review finds the fault already, before anything lands. What the line would save is not known.
- **Rejected**: the row worded again for another reader. What was refused is the step, not only its figures.
- **Rejected**: a refusal by `make decide`: a script sees that a line is filled, not that it is true.
- **Reopens**: a measurement of how many blocks for a case left out such a line prevents.
