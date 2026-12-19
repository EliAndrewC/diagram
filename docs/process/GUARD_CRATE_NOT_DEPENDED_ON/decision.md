# GUARD_CRATE_NOT_DEPENDED_ON: no crate builds on the guard

## The decision

No crate under `rust/` but the guard's own names `l7r_guard`, or one of its three families (`l7r_guard_run_state`, `l7r_guard_session`, `l7r_guard_tree_rules`, 494 T41), as a dependency, so a hook edit rebuilds the guard's crates alone; what another crate needs of the guard lives in the shared crates under `rust/guard/shared/` (`l7r_base`, `l7r_records`, `l7r_hooks`, `l7r_lane`, `l7r_queue`; one crate, `l7r_shared`, until 494 T40), which the refusal names instead (feature 451 T66, pinning T58's split).

## Its guards

| rule | mechanism |
|---|---|
| **no crate builds on the guard** (feature 451 T66, pinning T58's split: a hook edit rebuilt 32 crates while the gate's crates, `rust/mode_a`, the browser and the embedder named `l7r_guard`, and 1 once they named the shared crate `l7r_shared` instead, measured 2026-11-21 by T58's `measure.sh`; a crate that named the guard again would put the 32 back and fail nothing else). Every `Cargo.toml` under `rust/` (walked, `target` and hidden directories left out, so an untracked crate the workspace's `gate/crates/*` would build is read too) is refused where a dependency table names `l7r_guard` - `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, a target's or the workspace's, a `[*dependencies.l7r_guard]` table or a rename through `package` - and the refusal names `l7r_base = { path = "<its path from that crate>" }` as the form, and the other four, to take instead. The guard's own manifest and its families' are exempt, the guard being built of them (494 T41): no crate ships or tests the guard binary through a dependency (`l7r-guard.sh` and `hookbench` build it with `-p l7r_guard`) | [`l7r-gate check guard-deps`](../../../rust/gate/crates/checks/src/checks/guard_deps.rs) `--root <tree>`, in `make static` after the conflict check, 0.02 s; its tests (`guard_deps/tests.rs`, and `checks/tests.rs`'s fixture gate crate refused and the real tree passed) prove each form fires and each non-dependency (a `[package]` or `[[bin]]` name, a comment, a feature) stays quiet; no escape - take the shared crate that holds the piece |
