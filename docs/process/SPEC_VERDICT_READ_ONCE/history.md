## A verdict, not a mention (2026-08-29, 156 T25)

- **Weighed**: any occurrence of FAITHFUL in the spec, as the review gate then read it, or one on a line that reports a review.
- **Taken**: `line_names_review`, for the reason under it in `why.md`; measured against the 69 specs then in the tree, it changed none.
- **Rejected**: any occurrence: it passed a spec whose only one was NOT FAITHFUL, and prose about the word.
- **Reopens**: a reviewed spec refused because its line uses none of the four words, or an unreviewed one passed on its prose.

## The arbiter's ruling stands for the line (2026-10-10, 379 T09, plan D12)

- **Weighed**: a ruling past the round cap that the review gate takes as the verdict, or one it does not; and one tied to the spec's
  text, or to a record each tree keeps for itself.
- **Taken**: `ruling_stands`, on `accept` and `process-fault`, by the hash of what was judged, the header lines left out.
- **Rejected**: a ruling the gate does not take, which leaves the feature unable to land. An untracked record of each tree's own: another
  tree's push of an amended spec would pass on the old ruling.
- **Reopens**: a ruling lost to a change of the spec that amends nothing, or kept through one that does.

## A ruling asked for, not only one at the cap (2026-10-22, 409 T01, plan D2)

- **Weighed**: whether an ask about a review binds that review's gate as a ruling at the cap does, after an `accept` on an asked plan
  review was not honored at a push (409's `request.md`).
- **Taken**: `ruling_stands` for an ask that names the review with `REVIEW=spec`, its row holding the same hash.
- **Reopens**: an ask ruled on something other than the spec's review, taken for its verdict.

## One function for both gates (2026-10-27, 442 T01, FR-001, plan D1)

- **Weighed**: the merge's check mended to match the review gate, as it had been once already (commit 7da34e038a, found while landing
  387), or one function both ask. 440's landing had been refused by the merge's check on an asked ruling that the review gate took.
- **Taken**: `one_reader`, which the GM approved with that feature's other improvements (442's `request.md`), for the gates that refuse a
  push or a landing. The round counter's own reading stays apart.
- **Rejected**: a second mending: it had been done after the first refusal, and the two readings parted again.
- **Reopens**: a gate found reading the verdict for itself, or two gates that answer differently on one spec.

## A filing asks it too (2026-12-01, 468 T13)

- **Weighed**: a feature's directory filed onto `staging` whatever its spec carries, or held back until the verdict the review gate will
  ask for is there.
- **Taken**: held back, by the same function (`one_reader`).
- **Rejected**: filing it unasked: each batch of the landing lane then stopped at the review gate on specs not yet reviewed.
- **Reopens**: a directory filed that the review gate then refuses for its verdict, or one held back that it would pass.

## The row's two other rules left to their owners (2026-12-24, 524 T59)

- **Weighed**: the table row this decision was made from by 481 T10 also held a rule on the sync's lock and one on the search for a
  success criterion left behind. 481 T10 put the whole row in three decisions' directories: they could stay here or stand once.
- **Taken**: once each: the lock is `SYNC_IN_LOCK_BOUNDED`'s, the criterion `STALE_TERMS_SEARCHED`'s; neither is about a verdict.
- **Rejected**: keeping them here, which would state each in two places.
- **Reopens**: either owner's directory found without its rule.
- **Measurements**:
  - `measurements/results/2026-12-24T17-30-49Z/`: three gates ask the one function and none reads the verdict itself; of 440 specs, 345
    pass on a line and 7 on a ruling alone; 25 pass on a line though their last recorded verdict asks for changes.

## Where the code and the text disagreed at the close-out (524 T59, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `FAITHFUL_NOT` in `arbiter.rs` (527 T08): `NOT\s+\**FAITHFUL` wants whitespace directly after NOT, so a line `round 2: **NOT** FAITHFUL` is not seen as negated and counts as a verdict.
- **Taken**: the text stands, decided before the conversion ("a FAITHFUL line naming its review (no NOT, no mere mention)"), and the code is to follow, filed as 527 T08.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, by a rejected spec whose reviewer's NOT is bolded on its own being read as FAITHFUL at the push, the merge and the filing.
- **Reopens**: a spec its reviewer passed is refused because its FAITHFUL round line also bolds a NOT that negates something other than the verdict (527 T08).

## A NOT read through its markup, by every reader of the word (2026-12-25, 527 T08)

- **Weighed**: the pattern in `spec_verdict` widened alone, against one reading of the negation for every reader that looks for FAITHFUL.
- **Taken**: one reading, `rust/guard/shared/records/src/features/refusal.rs`: NOT and FAITHFUL with whitespace, markup or quote marks between
  them. `line_names_review`'s text is unchanged; the code now does what it says.
- **Rejected**: the one pattern alone. The builder queue took a last line `NOT FAITHFUL`, bolded or not, as FAITHFUL and would have handed
  out a refused spec's tasks; the round counter took it as the end of a pass; the event log logged the bolded form as FAITHFUL.
- **Reopens**: a refusal written with other words between the two, such as `NOT yet FAITHFUL`, found counted as a verdict.

## A ruling covers the spec's parts (2026-12-25, S1762)

- **Weighed**: the hash `ruling_stands` ties a ruling to, taken of `spec.md` alone or of the parts in its `spec/` folder too.
- **Taken**: the parts too, each by its name and its text above any Review history of its own. A spec with no part hashes as before, so
  every ruling recorded on one stands; no split spec, of 22, held a ruling on its review (observed 2026-12-25, method: a search of each
  one's `arbiter.jsonl`).
- **Rejected**: the old hash accepted beside the new for a split spec: a ruling would go on standing through a changed part.
- **Reopens**: a ruling lost when a spec is split and no word of it changed.
