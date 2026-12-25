A function refused as too long is split by its steps, not trimmed to just under the bar

The bar is 100 lines, clippy's `too_many_lines`, blank and comment-only lines not counted (`docs/guidance/engine/rust-code.md`,
"Functions"). A function no check has refused keeps it.

- `split_by_steps`: a function refused past the bar is mended by naming the steps it takes and giving each its own function. Both
  refusals, the lint's and `l7r-gate rust fn-length`'s, say so.
- `lower_bar_once_refused`: once refused, it passes again only at 70 lines or fewer (a GUESS).
- `pieces_held_too`: so does each function split from it: in any file the change touches, one whose name is new to that file and more than
  half of whose lines are the refused one's (a GUESS).
- `one_step_reason`: the one escape, for a function that is truly one step: `// ONE STEP: <reason>` in the comment directly above it, two
  words and eight characters or more (`GUARD_ESCAPE_STATES_REASON.reason_floor`, a ruling). It lifts the 70 alone; past 100 lines the lint's
  `#[expect(..., reason = "...")]` is owed too.
- `refusal_remembered`: a builder's tree counts as refused each function `rust fn-length` refused while the same task held the tree, and
  each one past the bar in the text the tree started from. The next task's hold starts with none of the first kind.
- `asked_of_the_mender`: `make lint-fix` and `make crate-checks` ask this first, with no compile, in a tree a builder holds. A tree no
  builder holds is not asked, and `make builder-checks` does not ask it.
