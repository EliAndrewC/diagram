# `rust/gate/crates/ci/` - what a push asks of the gate

`l7r-gate ci`, `switches` and `github-token`. Nothing here runs tests remotely; that was deleted.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `ci/gated.rs` | the route (gated or direct) and what a gated push must show |
| `ci/features.rs` | the feature a gated push names: named, complete, its spec's verdict |
| `ci/switches.rs` | `make switches`: `claims`, `port` and `research` of `docs/settings/switches.json` |
| `ci/config.rs` | the push's credential, from the secrets file |
| `ci/via_make.rs` | the refusal of a command not run through `make` |
