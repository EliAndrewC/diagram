---
kind: adopted
title: make builder-checks runs the format alone for a comment-only delta (485 T58)
for: a builder whose delta changes only comments (a citation, a doc line) pays no compile, test or lint in its tree; what a comment would break is found at the promotion
measured: 2026-12-15
measurement: one line inserted in rust/guard (485 T59, pool tree b1, load 15-21): a plain // line moved no check's key (test 0.7 s, lint 1.2 s, all kept, 449 T112); a /// line forced the test build 15.9 s, clippy 21.9 s, the coverage build 11.7 s and run 17.7 s, the test run spared by the binaries' key; 349 of the 415 PROCESS: lines under rust/ are doc comments; the citation trials' 4 to 9 minutes (485 T24, T33, T39) were several crates' builds, the dependents of rust/guard/shared (22 crates for lane), the gate's own rebuild (16-45 s), slot waits (44-80 s) and load
command: scripts/gates/l7r-gate.sh rust <step> --crate rust/guard, each step alone, split by its Phase lines; bash docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-15/485-t59-comment-cost/phases.sh T24 T33 T39
falsifier: a comment-only delta the skip passed that the correctness tier then finds red in lint (a doc line clippy refuses) or a doctest, or a skip that does not fire on a comment-only delta (485 T69: a tree started on staging ahead of develop)
threshold: one such red a week, or the skip missing in most comment-only trees, reopens it
cost: a doc line clippy refuses, or a doctest it breaks, is found at the promotion rather than in the builder's tree
last-audited: 2026-12-15
cadence-days: 30
covers: rust/gate/crates/rustc/src/rustc/comments.rs
---

<!-- PROCESS: CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing -->
485 T58 (the GM, 2026-12-15, `F485/request.md`, "2026-12-15: a builder's comment-only change compiles nothing (485 T58)") built the
skip. 485 T59 sized it, in `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-15/485-t59-comment-cost/results.md`. For plain `//` comments the check
cache already spared everything (449 T112 keys a `.rs` file by its code without plain comments), so the skip saves time on doc
comments alone. Those are most citations. On one crate it saves about 20 s of the first tier. Where the edited crate is
`rust/guard/shared`, it saves the builds and tests of every crate built on it. It does not save the `l7r-gate` rebuild that every
make call pays once the gate's own sources move.
