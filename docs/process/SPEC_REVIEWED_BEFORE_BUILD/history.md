## The spec judged by someone other than its author (2026-08-24, commit 090cd52610)

- **Weighed**: a session's own judgment of its spec, asking the GM more often, or an independent reviewer; from feature 126, specified
  with exceptions to what was asked. The GM's ruling of that day is in `docs/process/feature-work/part-1.md`; no rulings file records it.
- **Rejected**: asking the GM more often: it costs him the whole span he is away.
- **Rejected**: a review against the plan: it finds only whether the spec agrees with itself.
- **Taken**: `independent_review`, against the GM's own words.
- **Reopens**: a reviewed feature whose GM finds it built something other than he asked.

## A script at the push, not a habit (2026-08-24, commit 083fa70193)

- **Weighed**: the review left to each session, or its record asked for by a script; an audit found it mandated, unenforced and already
  skipped in practice.
- **Rejected**: judging whether the review was good: a script cannot.
- **Taken**: `unreviewed_refused`, with an escape that carries its reason. The same script asked for a settlement map's review.
- **Reopens**: refusals of a spec that was reviewed, or escapes for a spec, above 5 of the last 50 landed tasks (10%, a GUESS).

## The number claim (2026-08-30, 165)

- **Weighed**: the refusal kept whole, or a push of one new feature directory alone let through; two of the
  project's rules met, one claiming a number by that push and one refusing it (164 research.md, R4). The GM ruled it let through (165 request.md, item 3).
- **Rejected**: a claim known by its files being all new: `tasks.md` added to a spec already claimed passed it (165 research.md, R1).
- **Taken**: `number_claim_passes`; and `unreviewed_refused` widened from a changed `spec.md` to any change in the feature's directory,
  which closes the push after the claim (165 research.md, R2).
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
- **Taken**: refused, under `unreviewed_refused`, as an error there had been before.
- **Reopens**: a push refused so with nothing of any feature in it.

## Where the gate does less than the rule (2026-12-24, 519 T56)

- **Weighed**: the rule narrowed to what the gate reads, or kept as decided and the gate's two gaps filed as its faults.
- **Rejected**: the narrower rule: no ruling or task chose either gap.
- **Taken**: `unreviewed_refused` as decided, for all work whose spec review is missing; the gate's repair is filed as 519 T66.
- **Reopens**: 519 T66 finding that a push cannot be tied to its feature.
- **Measurements**:
  - `measurements/results/2026-12-24T03-31-24Z/`: 9 refusals for a missing verdict in the 30 archived days and the live one, none of them in the last 50
    landed tasks; 13 escapes, one of them for a spec.
