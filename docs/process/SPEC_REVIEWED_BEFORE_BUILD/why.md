A session is told to answer its own questions and not to stop for the GM. Its failure is to settle quietly a question he had already
answered: a request that farmhouses be placed before lanes was once specified with two exceptions, the code followed its spec, and
the work fell short with no instruction disobeyed. So the spec is judged before anything is built on it.

- **`independent_review`: the author has already argued themselves into each exception**, and a good argument for one is no evidence
  that it is wanted.
  - The reviewer reads the GM's words, since the failure is a departure from what he asked.
  - The letter alone does not pass, since a review for conflict with his words finds none in another thing that technically fits them.
  - The verdict goes by harm because a later round for an item that would harm nobody found nothing more, each time it was run. The
    listed mends are judged by nobody, which is the price.
  - It covers a feature's spec. A plan's decisions are `PLAN_REVIEWED_BEFORE_TICK`'s, and how many rounds a review may take is
    `ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped`'s.
  - No tool sees who wrote a verdict, or stops code written before it: the refusal comes at the push. No source says why nothing
    earlier was built.
- **`unreviewed_refused`: the review was mandated and had already been skipped**, so a script asks for it and not a habit.
  - It is asked at the push because that is when unreviewed work becomes everyone else's problem.
  - It checks only that a verdict is recorded, not its quality: the costly failure is forgetting the review altogether.
  - Any change in the feature's directory counts. Were only a changed `spec.md` read, a feature could claim its number unreviewed
    and then push its tasks and code, and its spec would never be asked for again.
  - Where the gate cannot name the features a push changes, or cannot ask whether a spec owes its verdict, it refuses, since
    otherwise no spec would be asked for.
  - A `spec.md` that is there but cannot be read owes its verdict, whatever it may say: nobody can tell that it was reviewed.
  - The code falls short of the rule in two cases: a push of a feature's code that changes nothing in its directory is not
    asked for a verdict, and a range git cannot read is taken for an empty push and passes. Both are faults of the gate.
  - The escape is for a spec superseded before it was built that `unbuilt_exempt` does not reach, because it already has tasks. It is the whole
    gate's one escape, so what its reason must hold, and what the gate still records, is
    `REVIEW_OWED_ON_OCCASION.escape_skips_refusal`'s.
- **`number_claim_passes`: a feature's number is claimed by pushing its new directory the moment the spec is written**, when no review
  can have happened. Refused that push, a session lost its number to another and had to renumber, sweeping 67 files, 51 of them
  wrongly.
  - Nothing built can hide in a push that holds one new feature's directory and nothing outside `specs/`, which is where the line is
    drawn: a second feature's directory, a file outside `specs/` or a change to a file already in the directory owes the verdict.
  - A file under `specs/` that belongs to no feature passes with the claim; the reason is not recorded.
  - `spec.md` must itself be among the new files, since a claim is the push that first brings the spec.
- **`unbuilt_exempt`: a spec that is only filed, or was dropped before it was planned, implements nothing**, so there is nothing for the
  review to come before.
  - It stops at `tasks.md`: a filed spec that gains one is being built, and one dropped after it was planned goes on owing its verdict.
