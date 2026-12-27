The code's research claims are checked against the research, and stay checked

- `every_decision_claimed`: each item of the Rust a hamlet's generation runs, and each section of the building-map procedures,
  carries a `Research:` claim for each decision it makes, or inherits its module's. A unit with none, a claim that does not
  parse, or one naming no question page is refused. Write or mend the claim (`make claims-coverage` lists them).
- `verdict_fingerprinted`: `docs/generated/claims-index.json` holds each claim's last verdict with fingerprints of the code and
  of the findings it was judged at. A claim with no row, or whose code or findings moved since, is owed a check.
- `callees_not_followed`: a change inside a function owes nothing to the claims of its callers.
- `owed_refused`: the push refuses an owed claim, at either state of the switch. Run the check it names (`make claims-owed`).
- `hand_in_own_claims`: of the owed claims, a pass that hands the claims gate its base - the one the lane asks of its own lint fixes,
  no builder's hand-in - is refused only for those its own work touches; the landing asks the rest.
- `recheck_scoped`: a page edit owes a full check to the claims resting on a block it changed. `make claims-triage` clears a
  claim whose blocks all stand, with no agent; one with no blocks recorded gets a triage.
- `counter_only_cleared`: a unit that only gained work counters, none reading a constant, owes no check.
- `switch_decides`: the claims switch says what an open finding does. At `report` it warns and is listed by `make
  claims-report`; at `clean` it refuses the push.
- `introduced_refused`: at `clean`, a finding the change introduced is fixed, in the code or the claim, and checked again.
- `carried_filed`: at `clean`, a finding a page edit or a new judgment surfaced on code the change left alone, or that rests
  on none of the lines it changed, refuses as unfiled until filed (`make claims-carry F=<n>`) with the feature being landed,
  or with the claims feature, 405, where the landing changes no engine file. Filed, it still refuses as an open finding.
- `known_drift_recorded`: at `clean`, a drift the change introduced, whose claim names the open task that fixes it, refuses
  until `make claims-known` records it with that task. One already at the base refuses as an open finding, recorded or not.
- `phase_task_clean`: a phase task of the Rust rewrite lands with no open finding in the code it changes, at either state.
- `closes_checked`: a `research record` feature closes only when each question it changed is cited by a checked claim, or
  recorded as decided by no code, or its check is held by an open standalone task (`FEATURE_CLOSES_WITH_REPORT.follow_up_held`).
  `make impl-check F=<n>` says what is missing and which task holds it.
- `push_escape`: `CLAIMS_OK="<reason>"` on the push skips the claims gate whole, and is recorded.
