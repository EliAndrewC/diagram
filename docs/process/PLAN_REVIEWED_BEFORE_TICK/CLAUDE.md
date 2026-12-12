A task is ticked, and its tick pushed, only on a current CLEAR review of the plan blocks it answers for

- `builder_tier`: every rule holds a task briefed at review-tier `builder`, a task no brief names at the tier in force; past
  it the push asks the tier's batched review instead.

**Refused**, judged by `rust/gate/crates/plan/src/plan.rs`:

- `tick_held`: `make tick`, a landing's first pass or a hand-in of a task while a block it answers for is owed - no
  `plan.md`, no `plan-review.json`, a block changed since its CLEAR verdict by more than a typo, or one ruled BLOCKED;
- `push_held`: by `scripts/gates/plan-gate.sh`, a push touching a feature that has a ticked task, read at HEAD, while a block
  the push answers for is owed; a feature with no ticked task passes.

**Owed:**

- `tick_scope`: a tick answers for its task's own section (one built inside another's, its host's) and what it cites, a
  ticked task's section or a `D<n>` block; the rest still owed is named, never refused on;
- `push_scope`: a push answers for each task it ticks, as its tick does, and each block it changes that a ticked task or no
  task owns; never an open task's section;
- `blocks_judged`: a verdict per block at its digest; a section with its own current verdict, a wording-only section and an
  unwritten stub, but at its own tick, owe nothing; a removed block is owed unless `plan-done.md` holds it; earlier texts kept
  under `TEXTS_CAP`;
- `build_half_later`: a build half's hand-in owes no section; its closing half's does;
- `reviewer_records`: the record is written by `make plan-verdict ... AS=spec-fidelity` alone, a declaration.

**Escape**: `PLAN_REVIEW_OK="<reason>"` for `tick_held` and `push_held`.

- `escape_when_held`: honored only where the gate holds something, recorded with the blocks held; where nothing is owed it is
  dropped, unrecorded.
- `other_holds`: the builder-stop hold and `make decide`'s deferral form are not this decision's rules.
