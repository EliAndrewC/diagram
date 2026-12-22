# T08: what the sweep of the other crates and the scripts folder sends to other files

Load this file when: you do T78, which puts the first list into the modules, or T23, whose folder holds the second. No account was cut that a comment
lacks. These are statements found untrue on 2026-12-22, each with what is true.

## Source comments (T78)

1. **`rust/gate/crates/research/src/lib.rs`**, head: "Nothing calls it in production yet: the Python stays the implementation". The Python is deleted, and the
   record tools (`make record`, `make quote-verbatim`) run this crate.
2. **`rust/phases/src/lib.rs`**, head: "its stage a thin Python function calling it". The Rust driver, `driver.rs`, calls each stage.
3. **`rust/mode_a/src/hand_sheet.rs`**, head: the caption placer "stays Python". It is `caption_place.rs` since; the same comment's next paragraph says the
   Python is deleted.
4. **`rust/gate/crates/owed/src/record/leaves.rs`**, head: "leaf pieces that Python still calls". No Python is left.
5. **`rust/gate/crates/tree/src/checks.rs`**, head: "those that stay Python". The same.
6. **`rust/guard/src/lib.rs`**, head: "one task at a time (T006-T049); until then the dispatcher holds none", and "the five crates under `shared/`". Every
   guard is here, and the shared crates are nine: `base`, `check_rounds`, `event_log`, `hooks`, `lane`, `queue`, `records`, `set_down`, `tree_walk`.
7. **`rust/guard/src/guards.rs`** ("the shared crates' five") and **`rust/guard/shared/base/src/lib.rs`** ("one of the five crates"): nine.

## Another file (T23, the review of the scripts folder's top level)

1. **`scripts/tool-registry.json`**, `_doc`: names `scripts/hooks/lib/usage_log.py` and `scripts/gates/check-tool-signals.py`. Neither is in the tree. The check is
   `l7r-gate check tool-signals`, and a tool records its runs by `l7r-gate log usage`.
