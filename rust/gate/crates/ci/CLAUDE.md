# `rust/gate/crates/ci/` - what a push asks of the gate

`karo-gate ci` and `github-token`. Nothing here runs tests remotely; that was deleted.
Paths are under `src/`.

| file | look here when |
|---|---|
| `ci/gated.rs` | the route (gated or direct) and what a gated push must show |
| `ci/features.rs` | the feature a gated push names: named, complete, its spec's verdict |
| `ci/idle.rs` | whether a gate run is the idle timer's (`karo-gate switches idle`); the other switches are the project's, `rust/maps/checks/src/switches.rs` |
| `ci/config.rs` | the push's credential, from the secrets file |
