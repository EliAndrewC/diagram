A feature's spec is independently reviewed before it is built, and its work does not ship without that review

- `independent_review`: before a feature is built, its finished `spec.md` is judged against the GM's request as he wrote it, by the
  `spec-fidelity` agent and never by the spec's author: does it specify what was asked, and add nothing that was not? Another thing
  that his words can be read as, met by the letter alone, does not pass. The verdict goes by harm: FAITHFUL where no item would do harm
  if built as written, such items listed for the drafter to mend with no later round. No escape.
  Instead of judging it yourself, dispatch `spec-cycle`.

**Refused at the push** by `scripts/gates/review-gate.sh`:

- `unreviewed_refused`: work of a feature whose `spec.md` has no verdict; any change in the feature's `specs/` directory asks for it,
  not only one to `spec.md`, and a gate that cannot tell refuses. Instead: run `spec-cycle` to its verdict, then push. Escape:
  `REVIEW_GATE_OK="<reason>"` on the push, for a spec superseded before it was built.

**Passed with no verdict:**

- `number_claim_passes`: a push that adds one new feature's directory, `spec.md` in it, and changes nothing outside `specs/` nor in
  another feature's directory.
- `unbuilt_exempt`: a spec whose `**Status**` line opens `Filed`, `Withdrawn` or `Superseded by`, while it has no task; the
  GM's review box in an older `tasks.md` is none.

What counts as a verdict is `SPEC_VERDICT_READ_ONCE`'s; a map's review is `REVIEW_OWED_ON_OCCASION`'s.
