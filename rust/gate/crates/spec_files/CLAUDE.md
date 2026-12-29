# `rust/gate/crates/spec_files/` - the text files a feature is worked in, by line

Of any project the factory works on. Paths are under `src/`.

| file | look here when |
|---|---|
| `lib.rs` | which words of `karo-gate record` are answered here, and `karo-gate coord` |
| `found.rs` | `make found-list` and `make found-close`: a feature's findings |
| `stale_terms.rs` | `make stale-terms`, and the review-round guard's search: where an old value still stands |
| `coord.rs`, `coord/handoff.rs` | `make lines` and `make append`; a feature's handoff file cut into parts |
