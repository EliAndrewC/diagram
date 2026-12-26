## What a script can see: found by the review, or before it (2026-10-19, 385 T84 and T86)

- **Weighed**: the plan review finding a misquoted GM and a figure with no method, as it did, against `make decide` refusing both
  first; and an escape against none (the step-back of 2026-10-18, `specs/385-approach-checklist/step-back-2026-10-18.md`, proposals
  A and C).
- **Rejected**: leaving them to the review: of that evening's 42 plan reviews four came back unreviewable, three for the GM's words and
  one for a figure.
- **Rejected**: an escape: rewording or adding his words clears a wrong refusal, and an unlabeled figure would come back from the review
  anyway.
- **Taken**: `before_review`, `gm_words_held` and item 4 in `figures_labeled`. The GM told the session to build the proposals
  (385's `request.md`, amendment 9).
- **Reopens**: plan reviews returned as unreviewable for a misquotation or an unlabeled figure, above 2 of the last 50 landed tasks (a
  GUESS).

## How far the lint reaches: the task's section, or every block sent to review (2026-10-26, 430 T05)

- **Weighed**: the two checks at `make decide` alone, against the lint run on every block `make plan-delta` would bundle, with a figure
  with a unit read anywhere, the red exit and the Approach block asked too (430's plan, D5).
- **Rejected**: `make decide` alone: the omissions the reviews of that day named were in what it did not read (430 T05's Approach,
  item 4).
- **Rejected**: an Approach block asked of every plan: one that holds none and does not opt in predates the checklist.
- **Taken**: `red_exit_routed`, `block_owed`, the unit figure in `figures_labeled`, and `make plan-delta` in `before_review`. The GM
  approved it as the fifth of seven proposals (430's `request.md`).
- **Reopens**: a block sent to review that the lint would have refused.

## What counts as a label, and what as a figure (2026-10-26, commits 4199ac2af7 and 741f9cda65)

- **Weighed**: the rule as first built, against what it met on its first plans: 427's coverage rule and a label on the next line of a
  wrapped sentence, and 431's figures that are a source's.
- **Rejected**: the rule as built: it refused a coverage floor, which measures nothing, and split a wrapped sentence from its label.
- **Taken**: in `figures_labeled`, the coverage floor as no figure, a wrapped sentence as one, and a source's verdict as a label. No
  task records it; the commits are its record.
- **Reopens**: a figure refused that its review would pass.

## A work phase's red exit: the arbiter's, or the budget's (2026-10-29, commit a048e8a0e1)

- **Weighed**: the arbiter's exit asked of every block, against passing the exit 444's FR-006 gives a phase over its budget.
- **Rejected**: the arbiter's alone: spec-fidelity ruled that exit not legitimate for such a phase.
- **Taken**: `make budget-change` in `red_exit_routed`.
- **Reopens**: an item 6 naming it that has nothing to do with a budget.

## A count: a figure or not, and how finely cut (2026-11-16, 449 T159)

- **Weighed**: a count ("183 lines") left to the review, against read as a figure; cut at `;` as a unit figure is, against by sentence.
- **Rejected**: left to the review: 449 T145's plan took five dispatches, three of them returned for a figure.
- **Rejected**: the cut at `;`: over sixteen reviewed sections it flagged 11 counts their reviews had passed, the sentence cut 3.
- **Rejected**: the plan's own parts as counts ("two tasks"): they name, and measure nothing.
- **Taken**: counts by sentence in `figures_labeled`. The GM approved the check (449's `request.md`, 2026-11-16).
- **Reopens**: a count refused that measures nothing.

## A differential's count: the author's word, or a verify report (2026-11-16, 449 T161)

- **Weighed**: the case count as any labeled count, against one that cites the runner's report of a whole run.
- **Rejected**: the label alone: the runner reruns only what a case declares, a declaration can be too narrow, and a comparison run by a
  hand-written loop would reach its review looking the same.
- **Taken**: `differential_cited`.
- **Reopens**: `make diff-run` no longer rerunning by declared sources.

## One finding a run, or all of them (2026-11-20, 451 T25)

- **Weighed**: the refusal on the first finding, against every rule run to the section's end and reported together.
- **Rejected**: the first alone: a section of four took four runs, and 353 of 492 refused sections held more than one.
- **Rejected**: item 4 read in the first Approach block alone: a block answered again carried its figure to the review.
- **Rejected**: item 4 read wherever it stands: it would have refused 444 T26 and T27 on a performance checklist.
- **Taken**: `all_at_once`, and item 4 of every Approach block in `figures_labeled`.
- **Reopens**: a section refused a second time for a finding the first run did not give.

## The deferral: the author's word, or a form (2026-11-20, 451 T17)

- **Weighed**: a found-and-left item as its author writes it, against one held to a reason, a filed task and an order, and a fix of a
  class to how its instances were found; the open task asked at each run, against once at the decision; the escape recorded by the
  Makefile, against by the tool (451's plan, D15).
- **Rejected**: the author's word: two first-round plan-review blocks of that window were deferrals with no order.
- **Rejected**: the open task asked at each run: a settled section would be refused because a task it names has landed.
- **Rejected**: the Makefile's record beside the tool's: it would be written twice.
- **Rejected**: "every crate", "every test" and "every suite" as classes: in the replay they named what a run covers.
- **Taken**: `deferral_formed`, `deferral_open`, `class_fix_shown` and `escape_kept`. The GM approved the proposal they carry out
  (451's `request.md`, improvement 4); 451's FR-012 asks an escape, with a recorded reason, of every refusal its FR-009 makes.
- **Reopens**: `DEFER_FORM_OK` taken in more than 10 of the last 50 landed tasks (20%, a GUESS; an upper bound, each escape taken as
  a task of its own).
- **Measurements**:
  - `measurements/results/2026-12-19T21-59-30Z/` - `DEFER_FORM_OK` taken 160 times from 2026-11-20 to 2026-12-18 over 105 sections
    and feature-wide runs, none in the span of the last 50 landed tasks; 98 of the 160 reasons, matched by words, say that no task
    waits on the follow-up or that it has no order, filed as 495 T54. The lint's refusals are logged nowhere, so none is counted.

## A multiple and a number in words (2026-11-22, 449 T203)

- **Weighed**: digits with a unit or a counted noun alone, against `704x` and "five captions" read too; the section's heading left
  unread, against read as the Approach is; and number words in item 4.
- **Rejected**: digits alone: the reviews of T202 and T209 came back unreviewable on those two forms, T202's multiple standing in
  the section's heading, which was not read.
- **Rejected**: words in item 4: 45 findings over every plan section, nearly all naming ("the three checks").
- **Rejected**: a rule's multiple ("past 2x") as a figure: it is a limit.
- **Taken**: both forms, and the section's heading, in `figures_labeled`.
- **Reopens**: a review returned for a figure in a form not read.

## A bundle's Approach block (2026-11-22, 451 T141)

- **Weighed**: a block for each task, against one under a heading that lists a bundle's tasks.
- **Rejected**: a block for each: small tasks are bundled so that the fixed cost, a section among it, is paid once.
- **Taken**: the listed heading in `block_owed` and `red_exit_routed`.
- **Reopens**: a bundle's task whose answers its shared block does not give.

## Why reviews take a second round: which causes a script can refuse (2026-11-26, 451 T308)

- **Weighed**: the causes of 56 later rounds, each candidate rule replayed over the sections those reviews read.
- **Rejected**: "N of M" as a count: 47 sentences flagged, of which the reviews had objected to one.
- **Rejected**: the GM cited by reference: three of the six rounds lost to his missing words, and no script follows a reference.
- **Rejected**: the task line judged at `make plan-delta` too: two blocks of one task would report it twice.
- **Taken**: `task_line_held`, with two wrong refusals in its replay accepted, one edit curing each; a `k` or `M` suffix and
  "20-odd minutes" in `figures_labeled`.
- **Reopens**: a wrong refusal of a task line that one edit does not cure.

## A task built inside another's section (2026-11-26, 451 T307; 2026-12-12, 483 T27; 2026-12-13, 477 T466)

- **Weighed**: the `Built here:` line judged first at the tick, against at `make decide`; the bold field form refused, against read;
  and a mention mid-line passed, against refused.
- **Rejected**: the tick alone: the line would first be judged after its host's review, which is to see it and rule on it (451
  T307's plan section, part 2, D5 and D6; its task line does not record it).
- **Rejected**: refusing the bold form: it is the template's own field style, and sections archived in it can be edited by no later
  decision.
- **Rejected**: passing the mid-line mention: 477 T437, named so, found no host, and its tick was refused.
- **Taken**: `built_here_stands`.
- **Reopens**: an absorbed task's tick refused though its host's section passed.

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
