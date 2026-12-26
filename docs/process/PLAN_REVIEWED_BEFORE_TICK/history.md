## A tick's and a push's scope under review-tier builder: every ticked section, or what each task lands (2026-12-09, 477 T311, T317)

- **Weighed**: 451 T84's scope, every ticked task's section and every block outside a section, against a tick answering for
  its own section and what it cites, and a push for what it lands and what it changes.
- **Rejected**: 451 T84's scope: other builders' sections, written in parallel, staled it, so check-2132 refused 477 T308's
  tick on 3 blocks though T308's own section was CLEAR in round 1 (477 T311), and every push of a busy feature was held on
  blocks no landing task touched, 477's plan.md 33 KB (477 T317).
- **Taken**: `tick_scope` and `push_scope`, the rest named and left to `make plan-delta`. The narrowing of
  451 T84's scope was ruled LEGITIMATE by the plan review of T311 (its `T311-scope` in 477's `plan-review.json`), and T317's
  (`T317-D1`) no narrowing beyond the task's line.
- **Reopens**: a shared block's narrowing that lands because no tick cites it and no push changes it.

## The builder-stop hold and the deferral form: in this decision, or not (2026-12-12, 483 T40)

- **Weighed**: keeping here the two rows 481 T16 sorted beside this decision's (the builder-stop guard, 451 T84; `make
  decide`'s deferral form, 451 T17), against leaving them out.
- **Rejected**: keeping them: neither refuses a tick or a push, and neither cites this decision; one is a builder stopping
  ready to land, the other a found defect filed.
- **Taken**: `other_holds`; their own home filed as 483 T42.
- **Reopens**: a change to the gate that one of them must follow.

## A procedure task's plan review: its close-out record, or a CLEAR verdict (2026-12-12, 485 T04)

- **Weighed**: judging a task whose procedure replaces the plan review (485 plan D2, D5) on a CLEAR verdict of its section, as
  every task is, against judging it on the close-out record `make procedure-close` writes into `plan-review.json`; and
  holding it there at the builder's stop or the hand-in, against at the tick, the push and the landing's first pass alone.
- **Rejected**: a CLEAR verdict: such a task writes no plan section and asks no `make decide`, so the plan review would hold
  every one of its ticks on a stub nobody reviews.
- **Rejected**: a hold at the builder's stop or the hand-in: the close-out's process-format runs and claims triage are dispatches the
  session makes after the hand-in, which a builder may not make, so the hold would wait on what cannot yet run (485 plan D5,
  citing 483 T36's line).
- **Taken**: the close-out row in `tick_held`, `push_held` and `reviewer_records`, as why.md's procedure-task bullet gives it.
- **Reopens**: a narrowing landed in a procedure task whose close-out passed, its plan never reviewed.

## The push past review-tier builder at staged-to-develop: owes nothing, or the correctness tier's review (2026-12-13, 483 T55)

- **Weighed**: the push at `staged-to-develop` owing nothing, as every tier but `develop-to-main` did (464 T09's rows), against
  it owing the review of the correctness tier's snapshot that moved `develop` to the batch's tip.
- **Rejected**: owing nothing: once 483 T55 had the correctness tier ask each snapshot's review before it moves `develop`, a
  move made round that ask would reach `main` read by no review (483 T55's plan section, the push's refusal).
- **Taken**: `builder_tier`'s rows at `staged-to-develop`, the reason in why.md (commit dbcdfc1dca, its test
  `at_staged_to_develop_the_push_owes_the_review_of_the_snapshot_that_moved_develop`).
- **Reopens**: a change on `develop` that reaches `main` read by no review at `staged-to-develop`.

## A close-out refused on its scope: no waiver, or a round arbiter's accept (2026-12-15, 485 T31)

- **Weighed**: `make procedure-close` taking no waiver, as `reviewer_records` has no escape, against a round arbiter's accept
  naming the task waiving the scope refusals of the files its ruling names by path.
- **Rejected**: no waiver: 485 T24's close-out stayed refused after the arbiter accepted it (`ask:t24-procedure-close`), so a
  binding ruling could not be recorded (485 T31's line).
- **Taken**: `RULED=<trigger>` in `reviewer_records`, the reason in why.md; the row records `ruled` and `waived` (commit
  1293bd3e5e).
- **Reopens**: a scope waived on a file its ruling does not name by path, or `RULED=` taken where no arbiter was asked.

## A close-out's format verdict from the round arbiter: its accept alone, or any ruling (2026-12-15, 485 T29)

- **Weighed**: the close-out's scope read against the branch's tip, against the point where the task's branch left it.
- **Rejected**: the tip: another lane's newer files were counted against 485 T24, which stood on an older base (485 T29's line, (a)).
- **Weighed**: `make procedure-close` taking only an `accept` on the format trigger as the format verdict, against taking any
  ruling on it (`accept`, `continue` or `process-fault`), as process-format's `old_text_to_arbiter` binds each.
- **Rejected**: the accept alone: the arbiter ruled `continue` on a third run's findings (`ask:gpf-format-run3`: no fourth
  run, the fixes made), a binding ruling the close-out could not take (485 T29's line, `ask:t24-procedure-close`'s tooling
  fix (b)).
- **Taken**: the point where the branch left, and any ruling, in `reviewer_records`; an hour's `change-route`, or a reply with no
  ruling, is none (commit 94910df472, its test `any_arbiter_ruling_on_the_format_trigger_is_the_format_verdict`).
- **Reopens**: a close-out passed on a `continue` whose ordered fixes were never made.

## A leftover stub removed after a CLEAR: reviewed again, or cleared by the tool (2026-12-18, 489 T90)

- **Weighed**: a `make task-add` stub removed beside its task's written section owed as any removal, against owed by nobody.
- **Rejected**: owed: 5 of the 32 reviews asked again after a CLEAR were for that alone, each CLEAR, 0.4 M tokens
  (`docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-18/489-t90-reviews-after-clear/results.md`).
- **Rejected**: clearing more by tool: 23 of the other 27 changed what a section says, where only a reader can tell a
  corrected figure from a changed decision; 3 were asked beside the first review and one mixed a stub with other text.
- **Taken**: `stub_removal_owes_nothing`, its limits in why.md.
- **Reopens**: a decision removed with a stub ruled unfilled.

## A task that lands no code: reviewed, or a filing checklist in the review's place (2026-12-18, 489 T89)

- **Weighed**: the plan review of a measurement task and of a task landing no code, against four questions its author answers
  in the plan section.
- **Rejected**: the review: 73 passes on tasks landing no code cost 9.5 M tokens and 1.68 h for 4 BLOCKED, each answered in
  text alone, and both BLOCKED measurements had left a checklist question open
  (`docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-18/489-t82-task-reviews/results.md`).
- **Rejected**: the measurement tag alone as the test: 477 T703 carried it and landed a fix, so the files the work changes decide.
- **Rejected**: a checklist the builder alone answers, at the end: the GM's yes was to a checklist answered when the task is
  filed (489's `request.md`), and a sample or an order settled after the work is settled too late.
- **Taken**: the checklist, in `blocks_judged`, asked by `make task-add` as why.md gives it, on the GM's yes (2026-12-18, 489's
  `request.md`, "the audit's answers").
- **Reopens**: tasks under a checklist reopened or repaired more often than reviewed ones, or code landed under one.

## A task with no review owed and no start: refused, or read from its brief (2026-12-20, 494 T73)

- **Weighed**: the commits of a wording-only or checklist task, read from its `make task-start` alone, or from its brief where
  it has no start.
- **Rejected**: the start alone: no brief names it, and 496 T33's documents were refused at their hand-in for want of it.
- **Rejected**: a start written by the brief: the landing, the stall check and the time breakdown would read a start nobody
  made (494 T73's plan section, decision 1).
- **Taken**: the time of the task's last brief, in `blocks_judged`; the task's own start is read first.
- **Reopens**: code landed under a checklist that a start of the task's own would have caught.

## A feature with no plan review, touched but not ticked: held, or passed (2026-12-20, 497 T71)

- **Weighed**: a push held for a missing `plan-review.json` in every feature it touches that has a ticked task, against only
  where the push ticks a task of it or changes a section of its plan.
- **Rejected**: every feature touched: 494 T60 reworded one open task's line of feature 476, never reviewed, and lane-624's 30
  changes were refused for it (2026-12-20T08:21Z).
- **Taken**: the narrower ask, in `push_scope`, text compared wherever it stands, so a roll-over asks nothing. Ruled CLEAR
  by the plan review of 497 T71 (its D1, D2 and D3 in 497's `plan-review.json`, 2026-12-20).
- **Reopens**: a decision landed in a feature with no review that the push passed as unchanged.

## A repair of an ejected change with its section unchanged: the verdict kept, or owed again (2026-12-20, 490 T45)

- **Weighed**: a verdict standing at its block's digest whatever code it was given to, against a verdict owed again where a
  repair hands in an ejected change's section unchanged (461 T136, D21 step 3's rule (iv); 485 T19 for a procedure task).
- **Rejected**: the digest alone: the reverted code's verdict would pass the repair's, which no reviewer read.
- **Taken**: the refusal, in `blocks_judged`, asked at the builder's review tier alone (485 T57 found it named by no rule).
- **Reopens**: a repair refused for an unchanged section whose review then found nothing new, often enough to cost more than
  it catches.

## A close-out task's own record: a second close-out, or its conversion's row (2026-12-22, 500 T62)

- **Weighed**: holding a close-out task (the conversion's checks as a task of its own) on evidence of its own, against the row
  `make procedure-close` writes for the conversion.
- **Rejected**: evidence of its own: the task is the gathering of the conversion's evidence, so a second set would judge nothing.
- **Taken**: `reviewer_records` writes the one row for both tasks, and a hold on the close-out names the
  conversion's command.
- **Reopens**: a close-out task ticked with its conversion's record missing, once.

## An archived section rewritten after its CLEAR: owed by every builder of the feature, or by its own task (2026-12-23, 519 T21)

- **Weighed**: a recorded block gone from the plan, its task archived at another text, bundled by every `make plan-delta` as
  removed, against only where that task is decided.
- **Rejected**: every tree: 511 T23's two such blocks went to its siblings' reviewers, and 511 T15's was BLOCKED on them. Dropping
  them everywhere: a decision rewritten and archived unreviewed would pass the push that lands it.
- **Taken**: the task's own, in `blocks_judged`.
- **Reopens**: a rewritten archived section that reached `develop` with no judgment having asked for it.

## Another open task's section: judged by every builder's `make plan-delta`, or by its own task's (2026-12-26, S1835)

- **Weighed**: every owed section judged wherever the command runs, against a held tree's own tasks' beside the ticked ones.
- **Rejected**: every section: all standalone tasks share one home, so 45 of 82 refusals in 23 hours named other tasks' files alone (S1831's
  `results.md`), faults the refused builder may not mend. Only the standalone home narrowed: a feature's plan has the same fault.
- **Taken**: `blocks_judged`, the held tasks' and the ticked ones'; `block_owed` and `TASK_APPROACH_ANSWERED.stamp_not_ahead` are asked of
  the same tasks. A tree held for a repair, and one held by no builder, still judges all.
- **Reopens**: a section that reached its tick with no review of its own having been asked.

## A new feature's first task: begun after its plan review, or while it runs (2026-11-25, 451)

- **Weighed**: no code before the plan review returns, as it was, against building the first task meanwhile.
- **Taken**: `start_not_held`: of 69 blocked reviews that could be read, 5 undid built work
  (`docs/process/audits/building-before-review-clears.md`), so the wait costs more than it saves. The GM
  raised it and approved it on its measurement: `specs/503-top-level-tidy/rulings-2026-11-25.md`.
- **Rejected**: the same for the spec's review, which would need the GM's own word and a measurement of first spec reviews.
- **Reopens**: a BLOCKED review undoing built work in more than 1 in 5 of the last 20 new features' first tasks, the share and the 20
  a GUESS.

## A withdrawn task's tick in a feature with no plan review: held, or passed (2026-12-21, 501 T32)

- **Weighed**: a withdrawal read as any tick, the filing holding it until the feature has a review, against a withdrawal
  asking none.
- **Rejected**: holding it: a withdrawal decides nothing for a review to read, and one held back still reaches `develop` by the
  promotion, where the gate refused eight batches in a row for 501's withdrawn T10 (lane-635 to lane-642, 2026-12-21,
  counted in the attempt logs by 501 T32's plan section).
- **Taken**: `push_scope` leaves a withdrawn task out; a written section removed beside one still asks its review. Ruled
  CLEAR by the plan review of 501 T32 (its D1 in 501's `plan-review.json`, 2026-12-24).
- **Reopens**: a built task ticked in the withdrawal's form to pass the gate.

## A sibling's verdicts that stand on staging: judged again, or read there (2026-12-12, 477 T425)

- **Weighed**: `make plan-delta` reading the tree's own record alone, against reading `staging`'s record of the feature beside it.
- **Rejected**: the tree's record alone: 485 T02's first review judged 9 blocks where 2 were its own, and was BLOCKED on
  blocks none of which was its own.
- **Taken**: `staged_verdicts_read`, on `make plan-delta`'s read alone.
- **Reopens**: a block passed on `staging`'s verdict that the tick or the push then holds.

## A task filed from another feature's request: its own feature's request alone, or both (2026-12-12, 477 T414)

- **Weighed**: a bundle holding its own feature's `request.md` alone, against one that adds each other request a block or a task
  line cites.
- **Rejected**: its own alone: 477 T407's review could not read the 483 request its section cites, as its reviewer said, and 13
  such citations stood in the plans and tasks (477 T414's plan section, a grep of 2026-12-12).
- **Rejected**: the cited part alone: a citation names no part. Whole, 483's was 44,821 bytes, which the reviewer searches.
- **Taken**: `cited_request_in_bundle`.
- **Reopens**: a review that ran out of room on a request it was carried.

## A close-out's evidence: the decision quiz kept, or dropped (2026-12-16, 485 T130)

- **Weighed**: `make procedure-close` asking a passed quiz beside the format verdict, the triage and the scope, against asking none.
- **Rejected**: the quiz: it was the trials' check, and took 8.7% of five close-outs' cost, its fix rounds not counted.
- **Taken**: `reviewer_records` without it, the GM's word (485's `request.md`, "the close-out's decision quiz"); `make
  decision-quiz` stays for a run by hand.
- **Reopens**: a converted decision, its close-out clear, found to mislead a reader.

## A builder's plan review: after the work, or beside it (2026-12-23, 516 T28)

- **Weighed**: the section written and sent once the work and its checks are done, against written and sent first, the work going on
  beside its review.
- **Rejected**: after the work: of 67 reviews in 24 hours 61 were sent after the builder's checks had run, and in the 29 followed
  whole the builder waited a median of 1.0 minute each.
- **Taken**: `reviewed_beside_work`, the GM's word (516's `request.md`, "the plan review beside the work"). That a review mostly adds
  edge cases or places not thought of, and seldom undoes the work, is his account there.
- **Reopens**: second reviews of a changed section that cost more than the early verdicts save.

## Four rules the code carried and the card did not state (2026-12-25, 528 T58)

- **Weighed**: this decision, `PLAN_LINTED_BEFORE_REVIEW`, `LATER_ROUND_READS_DIFF` and `BUILDER_STOPS_READY_TO_LAND`, as the owner of
  `stub_removal_owes_nothing`, `staged_verdicts_read`, `cited_request_in_bundle` and `reviewed_beside_work`.
- **Taken**: this decision: which blocks owe a verdict, what the reviewer is given and when it is asked are weighed together with
  what the tick asks.
- **Rejected**: `PLAN_LINTED_BEFORE_REVIEW`, what a script mends before a review; `LATER_ROUND_READS_DIFF`, a spec review's later round;
  `BUILDER_STOPS_READY_TO_LAND`, where a builder ends. None is weighed again when one of the four changes.
- **Reopens**: one of the four changed for a reason that is not the plan review's.

## Where a verdict stands: a checked-in file, one file a task, or outside git (2026-12-25, S1498)

- **Weighed**: the feature's checked-in `plan-review.json` with its merge driver, against each task's verdict in a file of its own, against a
  record in the git common directory.
- **Rejected**: the checked-in record: many tasks share it, and most hand-in conflicts named one (`why.md`). A file for each task: a verdict
  is still status that changes while others work, which 498's FR-013 keeps out of git.
- **Taken**: `one_record_every_tree`, the GM's ruling (S1498's file). It replaces `staged_verdicts_read`: with one record there is no other
  branch's to read.
- **Reopens**: a tick held, or passed, on a verdict given in another tree on another text.

## A build half's code: at its own hand-in, or with its closing half (2026-12-25, S1717)

- **Weighed**: its commit kept off `staging` until its closing half hands in, so that `staging` holds no task whose section is owed, against
  put there at once with its task left open.
- **Rejected**: kept off. S1588's build half, handed in at 3:57 PM, stood on its task branch alone until the GM asked for it at 4:29 PM. 78
  build halves were kept so since 2026-11-29; what the wait guarded is held by the closing half's own hand-in and tick, which owe the section.
- **Taken**: `build_half_later`: the hand-in moves `staging`, ticks nothing and writes `Leaves open: <task>` into its message.
- **Reopens**: a build half promoted alone that breaks what the closing half was to mend.

## The day the bundles are searched for a cited task told NOT FOUND (2026-12-26, S1766)

- **Weighed**: looking again whether a bundle still says NOT FOUND of a standalone task's decision that the task's file holds, on a set
  day, against at this decision's next assessment.
- **Rejected**: the next assessment: the one trigger here was an event, which no tool ever says is due, and the bundles in `/tmp` are
  swept, so a look at no set time may find none to read.
- **Taken**: a `date` trigger, 2026-12-29. The look: `grep -l 'names no feature or task' /tmp/l7r-check/plan-*/spec-cited.md`, which
  named 1 of 95 bundles of standalone tasks (measured 2026-12-26, that search) and should name none built after S1766 landed. The date
  is taken out once it is done.
- **Reopens**: a bundle that search names.

## A verdict its reviewer records twice: one round or two (2026-12-26, S1854)

- **Weighed**: counting every recorded verdict a round, against counting once what one review records again on the same text; and
  telling that review by the text's digest alone, or by the running review's agent id beside it.
- **Rejected**: every verdict a round: S1839's reviewer recorded its BLOCKED verdict twice, 17 s apart, to correct a date, and the
  second review was refused as a third until the round arbiter ruled. Of 1,587 pairs of a reviewer and what it judged in the reviewers'
  transcripts of the 8 days to 2026-12-26, 12 were recorded more than once: 5 within 17 s, the other 7 between 53 s and 23 minutes
  apart, most a reviewer resumed on an edited section.
- **Rejected**: the digest alone: an unchanged section sent to one new reviewer after another until one passed it would never reach
  the cap.
- **Taken**: `recorded_again_one_round`: the round's row carries the agent id of the running review, read from its plan hold, and
  the digest. Where no hold names one review alone (its agent ended, two at once), the verdict is a round, as before.
- **Reopens**: a review refused by the cap for a round that no separate review made, or a section reviewed past the cap uncounted.
