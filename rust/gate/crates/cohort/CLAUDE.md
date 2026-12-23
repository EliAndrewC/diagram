# `rust/gate/crates/cohort/` - the landing cohort and the push's checks

Two unrelated subjects share this crate, with three commands beside them.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `cohort.rs`, `cohort/` | `l7r-gate cohort`: the 48 seeds engine work lands on; the failures already known, the seed report, the room table |
| `push.rs` | `push-checks` and `push-gate`: what each push gate judges, and the push's checks in order (`--every` says every refusal, for the landing's first pass) |
| `open_features.rs`, `open_features/` | `make open-features`, and the work budget's standing under it |
| `close_check.rs` | `close-check`, the closing check's command line; its rules are the `reviews` crate's `closing` |
| `make_docs.rs` | `make docs`: `docs/generated/make-targets.html` from the Makefile |
