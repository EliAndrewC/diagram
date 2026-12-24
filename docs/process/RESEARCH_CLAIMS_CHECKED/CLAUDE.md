The code's research claims are checked against the research, and stay checked

- `every_decision_claimed`: each item of the map engine's Rust, and each section of the building-map procedures, carries a
  `Research:` claim for each decision it makes, or inherits its module's. A unit with none, a claim that does not parse, or one
  naming no question page is refused. Write or mend the claim (`make claims-coverage` lists them).
- `verdict_fingerprinted`: `docs/generated/claims-index.json` holds each claim's last verdict with fingerprints of the code and
  of the findings it was judged at. A claim with no row, or whose code or findings moved since, is owed a check.
- `callees_not_followed`: a change inside a function owes nothing to the claims of its callers.
- `owed_refused`: the push refuses an owed claim. Run the check it names (`make claims-owed`).
- `hand_in_own_claims`: a hand-in is refused only for owed claims its own work touches; the landing asks the rest.
- `recheck_scoped`: a page edit owes a full check to the claims resting on a block it changed; the others get one triage.
- `counter_only_cleared`: a unit that only gained work counters owes no check.
- `switch_decides`: the claims switch says what an open finding does. At `report` it warns and is listed by `make
  claims-report`; at `clean` it refuses the push. An owed claim or a claim out of form refuses at both.
- `introduced_refused`: at `clean`, a finding the change introduced is fixed, in the code or the claim, and checked again.
- `carried_filed`: at `clean`, a finding a page edit or a new judgment surfaced on unchanged code refuses until it is filed as an
  open task (`make claims-carry F=<n>`).
- `known_drift_recorded`: at `clean`, a drift whose claim names the open task that fixes it refuses until `make claims-known`
  records it for the GM.
- `phase_task_clean`: a phase task of the Rust rewrite lands with no open finding in the code it changes, at either state.
- `closes_checked`: a `research record` feature closes only when each question it changed is cited by a checked claim, or
  recorded as decided by no code. `make impl-check F=<n>` says what is missing.
- `push_escape`: `CLAIMS_OK="<reason>"` on the push skips the claims gate whole, and is recorded.
