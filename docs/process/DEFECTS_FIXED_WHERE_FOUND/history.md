## A small defect dropped for its cost, or kept to be fixed (2026-12-23, 528 T80)

- **Weighed**: twelve real but small faults closed for good, an audit having called each not worth a builder's time, against keeping
  them to be fixed. For the rule's place: this decision, `DEFECT_IS_WRONG_OUTCOME` and `EDGE_FINDING_CARRIED_AS_TASK`.
- **Taken**: `cost_is_no_reason_to_leave`. The GM ruled it: `specs/516-lane-builder-followups-11/request.md`, "2026-12-23: small fixes must
  be quick enough to make, and small representative tasks test that (RN-245)". The twelve left the open tasks and were kept whole.
  It stands here because it is weighed together with `filed_same_turn`: both say what a defect not fixed at once is owed.
- **Rejected**: `DEFECT_IS_WRONG_OUTCOME`: it says what a defect is, and these were agreed to be defects. `EDGE_FINDING_CARRIED_AS_TASK`: it
  says what a batch's review holds up, not whether a filed task may be dropped.
- **Reopens**: kept defects still unfixed once a small fix is cheap to make.

## Another's defect left, or fixed here (2026-08-17, 2026-10-01)

- **Weighed**: a defect with nothing to do with the work at hand left for its own feature, against mending it as part of that work; and an older
  failing check left alone under another's feature, as one wording then had it.
- **Taken**: `fixed_here`, whoever caused it. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-08-17.md`, and had the other wording struck:
  `specs/503-top-level-tidy/rulings-2026-10-01.md`.
- **Reopens**: work at hand that did not land for a week because of the defects mended with it.

## Asked first, or fixed (2026-09-12, 2026-10-04)

- **Weighed**: a session stopping to ask what to do about a bug it met, against fixing it.
- **Taken**: `fixed_here`, unasked. The GM ruled it twice: `specs/503-top-level-tidy/rulings-2026-09-12.md`, of bugs found along the way,
  and `specs/503-top-level-tidy/rulings-2026-10-04.md`, of a feature left to run alone.
- **Reopens**: a fix made in passing that broke something its own tests did not cover, in more than 5 of the last 50 landed tasks
  (a GUESS).

## The next step first, or the known defects first (2026-11-18, 449)

- **Weighed**: a port moving on to its next step with the last one's defects listed, against mending them as the port goes.
- **Taken**: `known_first`, in every copy that still lives. The GM ruled it: `specs/449-rust-codebase/request.md`, "2026-11-18,
  exactness again".
- **Reopens**: a port or a rewrite whose steps do not build on each other.

## Every defect in place, or the edge case filed (2026-12-05, 468 T165)

- **Weighed**: each finding fixed where it was met, against filing the ones that hold up work that mostly works.
- **Taken**: `filed_same_turn`, for the edge case and for what needs other files. The GM's question of that day raised it
  (`specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, RN-073); `EDGE_FINDING_CARRIED_AS_TASK` is the same choice in a batch's
  review.
- **Reopens**: filed defects outrunning the ones closed over the last 50 landed tasks.

## A passage of the workflow document, or a decision (2026-12-22, 503 T42)

- **Weighed**: the rule left as a passage of `docs/process/feature-work/part-2.md`, against a decision with a question that asks it.
- **Taken**: a decision (503 request.md, 2026-12-22), with `end_named` added, no question having asked it before.
- **Reopens**: a check that can see a defect noticed and not mentioned.
- **Measurements**: what the builders' reports say of the defects they left
  - `2026-12-22T22-18-38Z`: of 2,887 reports, 724 name a task filed for something found and left, and 308 name one that was not filed
