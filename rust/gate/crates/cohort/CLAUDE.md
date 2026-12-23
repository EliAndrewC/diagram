# `rust/gate/crates/cohort/` - the landing cohort and the push's checks

Two unrelated subjects share this crate, with three commands beside them.
Paths are under `src/`.

| file | look here when |
|---|---|
| `cohort.rs`, `cohort/` | `l7r-gate cohort`: the check of the 48-seed landing cohort, which nothing rolls or owes while the `port` switch is at `rust-only` (`make cohort` is `rust/phases/`'s); the failures already known, the seed report, the room table |
| `push.rs` | `push-checks` and `push-gate`: what each push gate judges, and the push's checks in order (`--every` says every refusal, for the landing's first pass) |
| `open_features.rs`, `open_features/` | `make open-features`, and the work budget's standing under it |
| `close_check.rs` | `close-check`, the closing check's command line; its rules are the `reviews` crate's `closing` |
| `make_docs.rs` | `make docs`: `docs/generated/make-targets.html` from the Makefile |
