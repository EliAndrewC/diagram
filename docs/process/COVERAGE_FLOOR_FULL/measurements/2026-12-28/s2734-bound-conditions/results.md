# The binding of an assert's condition, tried on the tree's own asserts (2026-12-28, S2734)

**What was run**: `scan` and `mended` of `rust/gate/crates/rustc/src/rustc/assertline.rs` and `mend.rs`, over a copy of every `.rs` file
under `rust/` at 1a1d8bab92, by a test written for it and deleted after.

| `assert!` messages on a line of their own | count |
|---|---|
| before the mends | 807 |
| after them | 9 |
| conditions bound | 740 |

(78 more messages, of any of the three macros, went into comments.)

**Does the rewritten code compile and pass?** The rewritten files of six crates (`rustc`, `lane_tier`, `lane_flow`, `process_checks`, `task_tree`,
`land_filing`: 136 files) were laid into the tree and `make rust-test` run: all compiled, all 2,270 tests passed.
They were then put back. The strict lint was not run over them.

**Against the refusals**: of the 229 refused messages with a value in an `assert!` (S2700's `count.py`, 2026-12-25T22:00Z to 12-28T22:30Z),
nearly all are short (`"{said}"`), so width seldom stops the mend. What the refusals do not show is whether each assert was a statement.

Bound: many of the 807 stand in files the coverage report leaves out, so 740 is a trial of the rewrite, not runs spared. The 147
runs are those whose every message is words alone or an `assert!`'s, less the 11 S2700 spares: the most this can spare.
