Review tier at `builder` as a measured trial, judged on five figures against the baseline before the switch

- `set_to_builder`: the knob `review-tier` (`make tiers`) reads `builder`, not its default `develop-to-main`; what each value
  asks of a builder, a tick and a push is `PLAN_REVIEWED_BEFORE_TICK.builder_tier`'s. It moves at a check-in alone, by
  `make tiers SET=review-tier=<value> REASON="<the figures>"` in the coordinator's tree.
- `five_figures`: the trial is judged by `make pre-review-figures UNTIL=<the check-in> HOURS=<48 or 168> N=60
  START=2026-12-09T14:48:38Z OUT=<dir>`, a change, a builder or a task counting only where every task it names was first
  briefed at or after `START`: (1) follow-up tasks filed and (2) tier-review findings a landed change, (3) changes reaching
  main an hour, (4) a task's builder wall minutes and (5) tokens, against the baseline (measurements.jsonl line 1).
- `check_ins`: part 3 at 2 days or 25 landed tasks, part 4 at 7 days or 100, whichever comes first (GUESSes), each keeping the
  knob or putting it back to `develop-to-main` on the figures; part 4 moves the label from `GUESS` to `MEASURED`. Both are taken
  and kept it (2026-12-25); the next is owed when validation resumes.
- `kind_tagged`: `make task-add` refuses a box carrying neither `KIND=<kind>/<domain>` nor a `[kind: <kind>/<domain>]` in its
  title (`structural`, `mechanism`, `local`, `speed` or `docs`; `tooling` or `map`) and writes `[kind: <kind>/<domain>]` on
  its line; a `FOLD_INTO=` note and the tier review's carry are asked none, and a box written otherwise is unchecked, its
  change `untagged`.
- `follow_ups_by_kind`: figure (1) is read by kind too, each follow-up under the kind of the change that shook it out
  (`untagged` where its tasks carry none), each kind's mean beside its expected rate: 1.5, 0.8, 0.1, 0.4 and 0.1 (GUESSes).

**Escape**: none. `kind_tagged` alone refuses; the rest are a setting and its measure, `make process-owed` listing each check-in
as it falls due.

Kept by hand, cited nowhere: `check_ins`, by the session that takes the check-in.
