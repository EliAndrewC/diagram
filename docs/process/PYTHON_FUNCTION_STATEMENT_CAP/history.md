## 2026-12-25: the Rust cap named as the replacement (S1391, filed as 524 T34)

- **Weighed**: whether `FUNCTION_SPLIT_BY_STEPS`, which now holds the cap on a Rust function as `hundred_line_cap`, replaces this decision.
- **Taken**: it does: the same ruling of 100, on the language the project's code is now written in, with a reasoned exception as here.
- **Rejected**: leaving no replacement named: that stood only while no decision owned the Rust cap.
- **Reopens**: a Python file is added under one of the five trees.

## 2026-12-24: a retired decision keeps its rules as decided (523 T84)

- **Weighed**: the check these rules named is gone. Either the card says only that the decision is retired, or it keeps each rule as it
  was decided, under the word that nothing fires. And whether the cap on a Rust function's length replaces this one.
- **Taken**: the rules are kept: `statements_capped`, `suppression_reasoned` and `root_config_pinned` say what a check would hold if
  Python came back. The Rust cap is not named as the replacement, since no decision owns it; giving it one is filed as 524 T34.
- **Rejected**: the bare notice, which would lose the old decision's reach, its refused suppressions and its escape.
- **Reopens**: a Python file is added under one of the five trees.
- **Measurements**:
  - `results/2026-12-24T15-04-19Z/` - whether the retirement holds: no Python file in the five trees and no check script; the path table in
    `rust/gate/crates/tree/src/checks.rs` still names the check, an arm nothing runs, its removal filed as 524 T35.

## 2026-11-10: retired with the Python checks (449 T78)

- **Weighed**: which static checks go with the Python: those whose only subject is Python source, or none until the last Python file has
  gone (449 FR-001b, 449 T78's plan section).
- **Taken**: those whose only subject is Python go at once, this one among them (commit ad8097a50b), by the GM's words in 449 FR-001b. All
  three rules stopped firing with it.
- **Rejected**: keeping it until the last file was ported: a change should no longer wait on static checks whose only subject is Python
  source. The cost, a regression in Python still being edited before its port, was told to the GM and accepted (449 T78's plan section).
- **Reopens**: a Python file is added under one of the five trees.

## 2026-10-10: the reach of the cap and its one escape (370 T03)

- **Weighed**: whether the cap stops at the folders the lint reads, and whether any suppression of the rule passes (370 D2, D3).
- **Taken**: it is held over all five trees, at the gate and at every push, by one script that prints both ways out
  (`statements_capped`), reading the root settings alone (`root_config_pinned`); a suppression passes only with its reason
  (`suppression_reasoned`).
- **Rejected**: leaving `pool/` and `tests/hooks/` out: that rested on a wrong premise, since only the old hand-drawn pool is frozen
  (feature 370's `spec.md`, Review history, spec-fidelity round 1, item 2). Turning on the lint's general rule against bare suppressions
  (`PGH004`): the plan review dropped it as scope creep, and the hole it closed, a bare `# noqa`, is closed by `suppression_reasoned` on
  `def` lines only (feature 370's `plan.md`, D1 and Review history, plan review round 1, item 2).
- **Reopens**: a kept-whole function has a sound reason that the escape cannot carry.

## 2026-10-10: 100 statements (370 T02)

- **Weighed**: the number, 50 or 100, and the unit, statements, lines or expressions (370 research R1, R2 and R3).
- **Taken**: 100 of ruff's statements, for `why.md`'s reasons under `statements_capped`; the GM's words are in feature 370's
  `request.md`. Twelve functions were over it.
- **Rejected**: 50: 61 functions were over it, and as the default, written into every generated settings file, its 638 repositories are in
  many cases a template copied and not a choice. Expressions: the count is inflated by every attribute and name.
  Lines: the constitution's Principle X clause 12 measures a function in logic units, not in raw
  lines (370 research R3).
- **Reopens**: the GM reconsiders the number; the survey's table stands in 370 research R1.
