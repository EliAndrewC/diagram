# 358-found-feature280-settlement-reviews-measured-fixed - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T00 The plan review the plan gate owes before any tick: `spec-fidelity` in its PLAN REVIEW mode on `request.md`, `spec.md` and `plan.md`
      `specs/358-*/` has no `plan-review.json`, and without it the plan gate (`rust/gate/crates/plan/src/plan/status.rs`, `plan-review-missing`) refuses every tick. The plan's four rounds were the general spec-review mode, which writes no such record. PE1, PE2 and the creek-mouth exception were each ruled in those rounds.
      one job: dispatch `spec-fidelity` in PLAN REVIEW mode on the three files; the reviewer records its JSON with `make plan-verdict F=358 FILE=<json> AS=spec-fidelity` (only the `spec-fidelity` subagent passes `AS=spec-fidelity`).
      before T01's tick, and before any other.
      research: rendering
      American spellings, hyphens only
      verify: DONE. spec-fidelity PLAN REVIEW CLEAR, recorded in plan-review.json
