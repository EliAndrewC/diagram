# `rust/gate/crates/lane_flow/` - the lane's flow test

Tests alone: the lane's real steps run on a scratch repository. It stands on the lane's command line and on every crate whose steps it runs,
and nothing builds on it. A builder who edits a lane crate alone does not run it; validation does, before `main` moves
(`CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation`).

| crate | look here when | builds on |
|---|---|---|
| `lane_flow` | a step of the lane changed: which case to extend is in [`src/flow/CLAUDE.md`](src/flow/CLAUDE.md) | `Cargo.toml` |
