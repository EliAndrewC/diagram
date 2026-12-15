A task is ticked, and its tick pushed, only on a current CLEAR review of the plan blocks it answers for

- `builder_tier`: the tick reads the review tier its task's brief carried, the push the tier in force; past `builder` the
  push asks a snapshot batch's tier review instead.

**Refused:**

- `tick_held`: `make tick`, a landing's first pass or a hand-in, while a block the task answers for is owed - no `plan.md`,
  no `plan-review.json`, a block changed since its CLEAR verdict by more than a typo, or one ruled BLOCKED; a task whose
  procedure replaces the plan review is held instead, the hand-in aside, until `make procedure-close` writes its close-out
  row, its own blocks owed nothing;
- `push_held`: the push to `main` and each first pass, for a feature its delta touches that has a ticked task, read at HEAD,
  while a block the push answers for is owed, or a procedure task it ticks has no close-out row.

**Owed:**

- `tick_scope`: the task's own section (its bundle's, or its host's) and the ticked sections and `D<n>` blocks it cites; the
  rest is named, never refused on;
- `push_scope`: each task it ticks, as its tick does, and each block it changes that a ticked task or no task owns;
- `blocks_judged`: a verdict per block at its digest;
- `build_half_later`: a build half's hand-in owes no section; its closing half's does;
- `reviewer_records`: a verdict is written by `make plan-verdict ... AS=spec-fidelity` alone, with no escape; a procedure
  task's row by `make procedure-close` alone, after it checks the evidence, its scope refusals waived only by `RULED=<trigger>`.

**Escape**: `PLAN_REVIEW_OK="<reason>"` for `tick_held` and `push_held`, every row the push owes.

- `escape_when_held`: honored only where the gate holds something; where nothing is owed it is dropped, unrecorded.
- `other_holds`: the builder-stop hold, `make decide`'s lint and the Approach block are not this decision's.
