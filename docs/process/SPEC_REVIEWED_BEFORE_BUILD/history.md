## The spec judged by someone other than its author (2026-08-24, commit 090cd52610)

- **Weighed**: a session's own judgment of its spec, asking the GM more often, or an independent reviewer; from feature 126, specified
  with exceptions to what was asked. The GM's ruling of that day is in `docs/process/feature-work/part-1.md`; no rulings file records it.
- **Rejected**: asking the GM more often: it costs him the whole span he is away.
- **Rejected**: a review against the plan: it finds only whether the spec agrees with itself.
- **Taken**: `independent_review`, against the GM's own words.
- **Reopens**: a reviewed feature whose GM finds it built something other than he asked.

## A script at the push, not a habit (2026-08-24, commit 083fa70193)

- **Weighed**: the review left to each session, or its record asked for by a script.
- **Rejected**: judging whether the review was good: a script cannot.
- **Taken**: `unreviewed_refused`, for the reason under that rule in `why.md`, with an escape that carries its reason. The same script
  asked for a settlement map's review.
- **Reopens**: refusals of a spec that was reviewed, or escapes for a spec, above 5 of the last 50 landed tasks (10%, a GUESS).

## The number claim (2026-08-30, 165)

- **Weighed**: the refusal kept whole, or a push of one new feature directory alone let through; two of the
  project's rules met, one claiming a number by that push and one refusing it (164 research.md, R4). The GM ruled it let through (165 request.md, item 3).
- **Rejected**: a claim known by its files being all new: `tasks.md` added to a spec already claimed passed it (165 research.md, R1).
- **Taken**: `number_claim_passes`; and `unreviewed_refused` widened from a changed `spec.md` to any change in the feature's directory
  (165 research.md, R2), for the reason under that rule in `why.md`.
- **Reopens**: a claim that carried something built.

## Map reviews leave this decision (2026-10-01, 294)

- **Weighed**: every moved settlement map reviewed before it ships, as this decision's table had it, or a map only on its occasion.
- **Taken**: the occasion, on the GM's words in 294 request.md. `REVIEW_OWED_ON_OCCASION` holds the rule and its reasons, and this card
  holds specs alone.
- **Reopens**: nothing here; its own history says what would.

## A filed spec (2026-10-08, 330)

- **Weighed**: a verdict asked of every spec a push touches, or none of one that is only filed; the check had refused 330's own
  landing (330 plan.md, D8).
- **Taken**: `unbuilt_exempt` for `Filed`, ended by a `tasks.md`.
- **Reopens**: a filed spec found built with no verdict.

## A withdrawn or superseded spec (2026-10-10, commit eb0ee9c4d6)

- **Weighed**: a verdict still asked when a filed feature is dropped, or none; the check refused the status edit that withdrew feature 345.
- **Taken**: `unbuilt_exempt` widened to `Withdrawn` and `Superseded by`, for a spec with no `tasks.md`. One that was planned keeps owing it.
- **Reopens**: a spec marked so to pass the push and built after.

## A running trial, let through and then not (2026-10-27, 438 T02; 2026-12-23, 502 T20)

- **Weighed**: a brief that only measures pushed with no verdict while it ran and left the engine unchanged (438 plan.md, D4), or owing
  one as any spec does.
- **Rejected**: the exemption, two months after it was made: the GM's sign-off dropped the trial form itself, a measurement task now
  asking what its result decides (502 T20).
- **Taken**: `unreviewed_refused` with no case for a trial, running or done.
- **Reopens**: a form of feature that measures and builds nothing coming back.

## A gate that cannot name the features (2026-12-23, 498 T05)

- **Weighed**: a push whose changed features the gate cannot name passed with none asked about, or refused.
- **Taken**: refused, under `unreviewed_refused`, for the reason under that rule in `why.md` (498 plan, T05's decisions; the comment in
  `scripts/gates/review-gate.sh`). That plan counts the rule as unchanged, since an error refused the push
  before it as well.
- **Reopens**: a push refused so with nothing of any feature in it.

## Where the gate does less than the rule (2026-12-24, 519 T56)

- **Weighed**: the rule narrowed to what the gate reads, or kept as decided and the gate's two gaps filed as its faults.
- **Rejected**: the narrower rule: no ruling or task chose either gap.
- **Taken**: `unreviewed_refused` as decided, for all work whose spec review is missing; the gate's repair is filed as 519 T66.
- **Reopens**: 519 T66 finding that a push cannot be tied to its feature; pushes that truly carry no change refused because their range
  could not be read, with no unreviewed spec among them; a code-only push that is a tweak of no feature refused for a spec verdict,
  because the gate tied its files to a feature that did not make the change.
- **Measurements**:
  - `measurements/results/2026-12-24T03-31-24Z/`: 9 refusals for a missing verdict in the 30 archived days and the live one, none of them in the last 50
    landed tasks; 13 escapes, one of them for a spec.

## Where the code and the text disagreed at the close-out (519 T56, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `spec_owes` in `arbiter.rs` (519 T81): `let Ok(body) = read_to_string(..) else { return false }` answers "owes nothing" for a spec.md that is there but cannot be read.
- **Taken**: `unreviewed_refused` stands as decided before the conversion, for all work whose spec review is missing; the code is to follow, filed as 519 T81.
- **Rejected**: the text brought to the code: it would accept what the fault does: a wrong write passes, since review-gate.sh finds the file, asks spec-owes, is told nothing is owed and lets the unreviewed spec's work through this check.
- **Reopens**: a feature with a reviewed spec is refused at the push only because its spec.md could not be read as UTF-8 text, and the review it asks for had been done (519 T81).

## A spec that cannot be read (2026-12-24, 519 T81)

- **Weighed**: a `spec.md` that is there but cannot be read refused as owing its verdict, or read with its unreadable bytes left out and
  judged on the rest.
- **Rejected**: judging the rest: a gate that cannot tell refuses, and the arbiter's ruling is tied to the spec's exact text.
- **Taken**: refused, under `unreviewed_refused`; only a `spec.md` that is not there owes nothing.
- **Reopens**: what the entry above names for 519 T81.

## The GM's box alone plans nothing (2026-12-24, 523 T56)

- **Weighed**: a filed spec given a `tasks.md` for the GM's review box alone read as planned, against read as having no tasks.
- **Rejected**: read as planned: a question put to the GM would make a spec nobody builds owe a review.
- **Taken**: `unbuilt_exempt` holds until a task stands in the file.
- **Reopens**: a feature with a task filed whose spec is passed as unbuilt.

## Met by the letter, or the thing he asked for (2026-12-27, 530 T17)

- **Weighed**: a further attempt after the first entry above, not enough because the rule was too loose: a spec was asked to match his words,
  which the letter can do. The case was a plan's: a limit on compilers ruled within his words that was not the shared one he had asked for.
- **Weighed**: a second, adversarial reviewer, or a sentence in the one there is.
- **Taken**: `independent_review` names the case, and `.claude/agents/spec-fidelity.md` says it. For a plan it is
  `PLAN_REVIEWED_BEFORE_TICK.letter_alone_narrows`. Answers RN-206 with `independent_review`. The GM's words are in `F491/request.md`, "2026-12-16/17: the total of simultaneous
  compilers, and why the build work misfired".
- **Rejected**: a second reviewer: he asked not to make the reviews costlier on one case. Whether the sentence would have caught it is to be
  tried on his words of that day, which the process reviewer holds.
- **Reopens**: a spec ruled FAITHFUL whose work he finds to be another thing than he asked for.

## The later rounds are told it too (2026-12-27, 530 T25)

- **Weighed**: a further attempt after the entry above, not enough because it was told to one of the two reviewers: a spec's rounds after the
  first go to `spec-fidelity-verify`, whose file batch 5 did not hold.
- **Weighed**: the sentence said again in that agent's file, or a pointer there to `.claude/agents/spec-fidelity.md`.
- **Taken**: said again, for the two things that round reads: a fix that meets an item by the letter is not resolved, and a changed passage
  that does so is an item. Unchanged text stays unread, as `LATER_ROUND_READS_DIFF.changes_read_alone` has it. `independent_review` reads as it did.
- **Rejected**: a pointer: the agent would have to open a second file for one sentence, on every later round.
- **Reopens**: a later round that rules an item RESOLVED, or a spec FAITHFUL, on a passage the GM finds to be another thing than he asked for.

## Should a spec review's findings be marked by their harm (2026-12-28, S2646)

- **Weighed**: the GM, 2026-12-28 2:05 PM ET: "when we're talking about things that get flagged during review, then I think in general we just
  need to distinguish between different types of things that get flagged". Plan reviews do since S2633.
- **Weighed**: the later rounds of spec reviews: 82 of 113 found nothing with a harm, and a mark would have ended 16 of 154 rounds, all 16
  followed by FAITHFUL (`measurements/2026-12-28/s2646-spec-rounds/results.md`).
- **Taken**: they should, by the words of the two reviewers' pages: FAITHFUL where no item has a harm, the items listed to mend. Nothing is changed
  by this entry; the change is a task of its own.
- **Rejected**: a `harm` field, a refusal until mended and a second look, as for plans: code for 9 minutes of reviewer time in 12 days.
- **Reopens**: a spec passed with a listed mend that turns out to have mattered.

## The verdict goes by harm (2026-12-28, S2668)

- **Weighed**: a first attempt at this trouble, built as the entry above decided: a round paid for items that would harm nobody.
- **Weighed**: the reviewers' two pages alone, or the drafter's page with them. The program `make spec-cycle` tells the drafter that a verdict
  is FAITHFUL and does not hand it the reply, so items listed there would have been lost.
- **Taken**: `independent_review` says that the verdict goes by harm, and both reviewers' pages say how. `.claude/agents/spec-amend.md` has the
  drafter read the saved reply and apply what stands under `TO MEND:`. Nobody judges
  the mends; an item whose harm the reviewer cannot tell counts as one with a harm.
- **Rejected**: the reply sent on by the program: code, where the reply is already kept in a file the drafter can open.
- **Reopens**: a listed item left unapplied with no word why, or one that turned out to have mattered.
