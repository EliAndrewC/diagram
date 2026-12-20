## Older features: a number cutoff, an exemption once fully ticked, or held as any other (2026-09-13, 243's Out of scope)

- **Weighed**: a feature-number cutoff, an exemption for a fully ticked feature, or no exemption.
- **Rejected**: the cutoff: that scoping was ruled NOT LEGITIMATE on feature 239 (239 T17).
- **Rejected**: the fully ticked exemption: feature 239 was fully ticked when its narrowings were pushed, so it would let
  through the incident the gate exists for (243 research R1).
- **Taken**: no exemption, in `tick_held`; the GM accepted the cost for older specs the same day (2026-09-13, in 239's
  `request.md`, quoted in 243's spec; no task or gm-rulings entry records it).
- **Reopens**: the gate's refusals of a feature numbered below 243 above 10% of the last 50 landed tasks, the tasks by
  main's tick commits, the refusals in their span by `make guard-log GUARD=plan-gate`, each refusal taken as a task of its
  own, so a bound; the share and the window a GUESS (483 T45).

## A plan's verdict: one for the whole plan, or one per block (2026-10-13, 375 amendment 11, FR-043, D60)

- **Weighed**: one verdict staled by any edit of the plan, against a verdict per block, a block owed only when it changes.
- **Rejected**: the whole plan: on feature 374, sixteen whole-plan reviews, run after nearly every batch because an edit
  outside a task's section staled the plan's verdict, cost 13.7 million input tokens, each re-judging every earlier decision
  (375 plan, Amendment 11; the GM's question in 375's `request.md`).
- **Taken**: `blocks_judged`, per block at its digest, a typo-scale change forgiven; a removed block owed unless the archive
  moved it.
- **Reopens**: a narrowing passed because its block's digest matched, or a block owed on a change no reviewer would rule on.

## A section that decides nothing new: reviewed, or declared wording only (2026-10-19, 385 T118, D137)

- **Weighed**: reviewing every task section, against a section whose Decisions block declares `**Wording only.**` owing none.
- **Rejected**: reviewing it: a claim relabel, a comment or a glossary entry decides nothing new for the reviewer to rule on
  (385 T118).
- **Taken**: the declaration, in `blocks_judged`, undone by a `**D<n> - ` line beside it (385 D137).
- **Reopens**: a decision landed under a wording-only declaration.

## What a tick and a push answer for: the whole feature, or the tasks ticked (2026-11-21, 451 T84)

- **Weighed**: judging the feature's whole plan at each tick and push, against the blocks outside every task's section and
  the sections of the task ticked and those ticked before it, never an open task's.
- **Rejected**: the whole feature: every one of 451's 16 landings of 2026-11-20/21 took `PLAN_REVIEW_OK`; replayed, 14 of 16
  were owed on the whole feature, 2 not at all; 6 of the 16 (the 2 among them) owed nothing of their own and 4 more only a
  filled template's old heading, so the escape stood aside correct work at 10 landings (451 T84's plan section, item 4).
- **Taken**: the tasks ticked, the scope 477 T311 and T317 later narrowed further (below).
- **Reopens**: an open task's section landing unreviewed.

## A bundle of small tasks: one section and one verdict, or one a member (2026-11-22, 451 T141)

- **Weighed**: a section and verdict per member, against the bundle's one each.
- **Rejected**: one a member: each task paid the whole fixed cost (a section, `make decide`, review rounds) whatever its
  fix's size, and the GM asked for small defects bundled (2026-11-22, 451 T141's line).
- **Taken**: in `tick_scope`, as why.md gives it.
- **Reopens**: a member's decision passed unread under the bundle's verdict.

## An escape where the gate owes nothing: honored and recorded, or dropped (2026-11-26, 451 T261, T262)

- **Weighed**: the plan gate passing an unstarted task's unfilled stub, against leaving the gate as it stood (451 T261, filed
  on the escapes' reasons naming unfilled template sections of tasks not started).
- **Rejected**: passing the stub: 451 T261 was withdrawn before any code, its premise false - 12 escape records replayed at
  their commits showed the gate already dropped such a stub since 451 T84, and owed nothing in 7 of 12 (451 T261).
- **Weighed**: honoring `PLAN_REVIEW_OK` before the gate is asked, against asking the gate first and dropping an escape it does
  not need.
- **Rejected**: honoring it first: a standing reason carried from push to push was recorded where the gate owed nothing in 7
  of 12 replays, and 155 of the 160 escape records of 2026-11-25/26 named a cause the gate never had (451 T262).
- **Taken**: `escape_when_held`, an honored escape's record carrying the blocks held.
- **Reopens**: an escape needed where the gate reports nothing owed.

## A removed stub of a withdrawn task, or of one built inside another: owed, or exempt (2026-11-26/27, 451 T359, 451 T307 part 2)

- **Weighed**: such a removed stub owed as any change, against exempt, a filled block removed still owed.
- **Rejected**: owed: a duplicate's only way out was a landing reviewing nothing (451 T359's line), and a task built inside
  another was refused on its stub (`plan/inside.rs`).
- **Taken**: in `blocks_judged`, as why.md gives it.
- **Reopens**: a decision removed with a stub ruled unfilled.

## An edit while the review runs: the record taken, or refused (2026-11-26, 451 T308)

- **Weighed**: taking the record over the section as it stands, against refusing it where the section changed mid-review.
- **Rejected**: taking it: the verdict would clear words no reviewer read; its first building unexplained, 451 T308 had
  `make decide` say so, 8 of 135 rounds' records refused (`plan.rs`'s `KEPT`).
- **Taken**: in `blocks_judged`, as why.md gives it.
- **Reopens**: a record refused on an edit no reviewer would rule on.

## An unwritten task stub: owed in every review, or at its own tick alone (2026-11-27, 451 T462)

- **Weighed**: a `make task-add` stub owed in every judgment like any block, against owed only by its own task's tick.
- **Rejected**: every judgment: T448's stub rode in other tasks' `make plan-delta` bundles, and four CLEAR rounds reviewing
  nothing tripped the round cap, holding every plan-delta dispatch of feature 451 (451 T462).
- **Taken**: the stub unwritten until its text differs, in `blocks_judged`.
- **Reopens**: a written section read as a stub.

## Earlier block texts: kept without limit, or capped (2026-11-27, 451 T478)

- **Weighed**: the plan index keeping every earlier text it answers with, against pruning the least recently read past a cap.
- **Rejected**: no limit: 60 files, 728 KB after one 35-task landing check and plan push, growing with each answer (451 T478).
- **Taken**: `TEXTS_CAP`, 4 MiB, a GUESS sized from that measurement, about five such passes (`measurements.jsonl` line 1),
  in `blocks_judged`.
- **Reopens**: refetches of pruned texts showing in a tick's time.

## The tick's check: at the landing alone, or at the hand-in too (2026-11-27, 461 T06, T08)

- **Weighed**: the plan review asked at the landing's tick and first pass alone, against the hand-in's first pass in the
  builder's tree asking each task's tick check as well.
- **Rejected**: the landing alone: the night's 19 refusals before a gate were plan review owed 6, audit entry 5, tripwire 4,
  ledger row 3 and unclear 2 (summing to 20 in 461's spec too, unexplained), all but the tripwire a builder's to answer, and each reached the landing (461 plan D4).
- **Taken**: `tick_held` asked by `make builder-done`'s first pass too, over the working tree against the hand-in base,
  refused with its command and nothing committed (461 T06, T08).
- **Reopens**: a hand-in refused on a block its builder cannot answer.

## A build half's hand-in: owes its section, or leaves it to its closing half (2026-11-27, 461 T44)

- **Weighed**: asking a build half's hand-in for its plan section like any hand-in, against putting that ask off.
- **Rejected**: asking it: the section is the closing half's to write, so a build half's hand-in was refused by its own first
  pass whoever ran it (461 T44).
- **Taken**: `build_half_later`, every other ask kept.
- **Reopens**: a closing half that lands without its section reviewed.

## A measurement's hand-in: its section put off, or owed as a fix's (2026-11-28, 461 T75)

- **Weighed**: a measurement's section put off at hand-in (461 T44), its record in the section's place, or its section
  written and reviewed before it hands in.
- **Rejected**: putting them off: the landing's tick still asked them, so the lane's batch 462-2 stopped at 462 T278's tick
  on its stub's Approach block and its unreviewed blocks (461 T75).
- **Rejected**: the record in the section's place: the landing would have to learn a task's kind after its tree is released
  and waive two asks every other task owes (461 T75's plan section).
- **Taken**: the section owed, `build_half_later` putting off a build half's alone.
- **Reopens**: a measurement's hand-in refused on a section its record cannot answer.

## Where the plan review is asked: by each builder, or at a later tier (2026-11-28, 461 T171, T173)

- **Weighed**: each builder's plan section reviewed before its hand-in, against a builder's commit carrying a `Decisions:`
  list and the review batched at a later tier, a knob `review-tier` choosing.
- **Taken**: the knob, the GM's choice of develop-to-main as its start (461 T171, FR-012 as amended 2026-11-28); the plan gate
  read at `builder` alone, `builder_tier` (461 T173).
- **Reopens**: the pre-review trial's measurements (`BUILDER_PRE_REVIEW`) moving the knob.

## The push past review-tier builder: owes nothing, or the batch's tier review (2026-11-29, 464 T09)

- **Weighed**: the push's seam at a later tier left empty (461 T173), against it returning a snapshot batch's tier review
  while owed or red.
- **Rejected**: the seam empty: 464's spec has `main` move only on a green batch, the review included (its task review,
  `specs/464-develop-to-main-tier/spec.md`), which an empty seam let a push go round (464 T09).
- **Taken**: the batch's tier review as `builder_tier`'s rows at develop-to-main, as why.md gives them (464 T09).
- **Reopens**: a batch's push held on a review the runner already read green.

## A tier review's finding on a change the batch ejected: still red, or answered (2026-11-30, 464 T138)

- **Weighed**: the batch's review red until each finding is fixed, against a finding on a change the lane ejected answered by
  the ejection.
- **Rejected**: red until fixed: lane-41 was refused `(tier-review-red)` on a finding whose change it had ejected
  (2026-11-30, `lane-41-2.log`; 464 T138).
- **Taken**: the ejected change's finding answered, in `builder_tier`; a finding on a change still in the batch stays a row.
- **Reopens**: a finding answered by an ejection whose change returns in a later batch unreviewed.

## A tier switch: read at the tick, or from the task's brief (2026-12-09, 477 T309)

- **Weighed**: the tier in force when a task is ticked, against the tier its brief was written at.
- **Rejected**: the tier at the tick: the switch refused 477 T307's tick for a review its brief had said not to ask, ruled a
  process fault (`ask:pre-review-switch-blocks-old-ticks`).
- **Taken**: the brief's tier, in `builder_tier`, the task's last brief line read; one with no tier recorded read by its
  time (commit f61cc77a1b), since the ruling put the trial's start at the first brief line carrying builder.
- **Reopens**: a task briefed twice across a switch judged by the wrong brief.

## A tick's and a push's scope under review-tier builder: every ticked section, or what each task lands (2026-12-09, 477 T311, T317)

- **Weighed**: 451 T84's scope, every ticked task's section and every block outside a section, against a tick answering for
  its own section and what it cites, and a push for what it lands and what it changes.
- **Rejected**: 451 T84's scope: other builders' sections, written in parallel, staled it, so check-2132 refused 477 T308's
  tick on 3 blocks though T308's own section was CLEAR in round 1 (477 T311), and every push of a busy feature was held on
  blocks no landing task touched, 477's plan.md 33 KB (477 T317).
- **Taken**: `tick_scope` and `push_scope`, the rest named and left to `make plan-delta`.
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
- **Rejected**: a hold at the builder's stop or the hand-in: the close-out's process-format runs and quiz are dispatches the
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

- **Weighed**: `make procedure-close` taking only an `accept` on the format trigger as the format verdict, against taking any
  ruling on it (`accept`, `continue` or `process-fault`), as process-format's `old_text_to_arbiter` binds each.
- **Rejected**: the accept alone: the arbiter ruled `continue` on a third run's findings (`ask:gpf-format-run3`: no fourth
  run, the fixes made), a binding ruling the close-out could not take (485 T29's line, `ask:t24-procedure-close`'s tooling
  fix (b)).
- **Taken**: any ruling, in `reviewer_records`; an hour's `change-route`, or a reply with no ruling, is none (commit
  94910df472, its test `any_arbiter_ruling_on_the_format_trigger_is_the_format_verdict`).
- **Reopens**: a close-out passed on a `continue` whose ordered fixes were never made.

## A leftover stub removed after a CLEAR: reviewed again, or cleared by the tool (2026-12-18, 489 T90)

- **Weighed**: a `make task-add` stub removed beside its task's written section owed as any removal, against owed by nobody.
- **Rejected**: owed: 5 of the 32 reviews asked again after a CLEAR were for that alone, each CLEAR, 0.4 M tokens
  (`docs/records/measurements/2026-12-18/489-t90-reviews-after-clear/results.md`).
- **Rejected**: clearing more by tool: 23 of the other 27 changed what a section says, where only a reader can tell a
  corrected figure from a changed decision; 3 were asked beside the first review and one mixed a stub with other text.
- **Taken**: in `blocks_judged`, as why.md gives it: never a stub in a BLOCKED round, nor one whose reviewed text is not found.
- **Reopens**: a decision removed with a stub ruled unfilled.

## A task that lands no code: reviewed, or a filing checklist in the review's place (2026-12-18, 489 T89)

- **Weighed**: the plan review of a measurement task and of a task landing no code, against four questions its author answers
  in the plan section.
- **Rejected**: the review: 73 passes on tasks landing no code cost 9.5 M tokens and 1.68 h for 4 BLOCKED, each answered in
  text alone, and both BLOCKED measurements had left a checklist question open
  (`docs/records/measurements/2026-12-18/489-t82-task-reviews/results.md`).
- **Rejected**: the measurement tag alone as the test: 477 T703 carried it and landed a fix, so the files the work changes decide.
- **Rejected**: a checklist the builder alone answers, at the end: the GM approved it "at filing", and a sample or an order
  settled after the work is settled too late.
- **Taken**: the checklist, in `blocks_judged`, asked by `make task-add` as why.md gives it, on the GM's yes (2026-12-18, 489's
  `request.md`, "the audit's answers").
- **Reopens**: tasks under a checklist reopened or repaired more often than reviewed ones, or code landed under one.

## A task with no review owed and no start: refused, or read from its brief (2026-12-20, 494 T73)

- **Weighed**: the commits of a wording-only or checklist task, read from its `make task-start` alone, or from its brief where
  it has no start.
- **Rejected**: the start alone: no brief names it, and 496 T33's documents were refused at their hand-in for want of it.
- **Rejected**: a start written by the brief: the landing, the stall check and the time breakdown would read a start nobody
  made (451 T332).
- **Taken**: the time of the task's last brief, in `blocks_judged`; the task's own start is read first.
- **Reopens**: code landed under a checklist that a start of the task's own would have caught.
