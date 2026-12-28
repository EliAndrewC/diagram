# `rust/gate/crates/wait_reply/` - the wait for an agent's reply, and the close-out's dry run

A crate of its own because it changes more often than `reviews`, on which it builds; only `lane_dispatch` and the reviews' program build on it.
Paths are under `src/`.

| file | look here when |
|---|---|
| `wait_reply.rs` | `make wait-reply FORM=`: the forms and the line each reply opens with; `PRIOR=`, an agent resumed; `FORM=workflow`, a workflow's result |
| `wait_reply/close_out_dry.rs` | a change to `.claude/workflows/close-out.js`: that workflow run by node against a stubbed `agent()` (`close_out_dry/harness.js`) |
| `wait_reply/close_out_dry/drift.rs`, `cap.rs`, `closing.rs`, `filed.rs`, `held.rs`, `base.rs` | its steps: process drift, filings at the task cap, the last format run, the last steps' records, the code faults an open task already holds, the base its text checks are told |
