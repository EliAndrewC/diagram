Whether a feature's spec carries its review verdict has one answer, whichever gate asks

- `one_reader`: every gate that refuses a push, a landing or a filing for want of a spec's verdict asks `spec_verdict` in
  `rust/gate/crates/arbiter/src/arbiter.rs`, and reads neither `spec.md` nor a ruling for it itself. In place of a reading of
  its own, a new gate calls that function, or from a shell `scripts/gates/karo-gate.sh arbiter spec-verdict <the feature's
  directory>`, whose exit is 0 where there is a verdict.

**What counts as a verdict**, either of:

- `line_names_review`: a line of `spec.md` holding `FAITHFUL`, in capitals, that also names the review it reports, by one of the words
  status, verdict, round or spec-fidelity. A line saying NOT FAITHFUL never counts, nor does the bare word in prose. Write the round's
  line in the `## Review history`: `- spec-fidelity round 2: FAITHFUL`.
- `ruling_stands`: with no such line, the round arbiter's `accept` or `process-fault` on the spec's review, at the review's round cap (five
  rounds, the GM's ruling of 2026-09-12; `ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped` sets it) or on a question asked with
  `make arbiter-ask ... REVIEW=spec`, while the spec, the parts in its `spec/` folder too, reads as it did when ruled on. A `continue` is no verdict. Once the spec is
  amended the ruling lapses: have it reviewed again.

None of the three has an escape. What a gate refuses for want of a verdict, and any way past that, is the gate's own decision's:
`SPEC_REVIEWED_BEFORE_BUILD`'s at the push, `PAID_CI_RUN_CONDITIONS`'s at the gated landing, `LANDING_TAKES_FINISHED_WORK`'s at a filing.
