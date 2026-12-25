A refused function was being mended by moving a few lines out of it. That satisfies the bar and leaves the function as hard to read as it
was: one refused at 106 lines came back at 91. The bar alone cannot tell such a trim from a split, so a refusal lowers it.

- `split_by_steps`: a step is a part that stands on its own and can be named, which is what makes the split easier to read than the
  whole. No check can judge whether the parts are steps; the lower bar only makes a trim not enough.
- `lower_bar_once_refused`: 70 is a GUESS. The lengths in the tree suggested no value: they do not bunch just under 100 (68 functions
  of about 32,000 stood at 96 to 100 lines, measured 2026-12-19). A function never refused keeps 100, since that cap was ruled on its
  own and nothing here is a call for small functions.
- `pieces_held_too`: otherwise the length could be moved whole into one new function. The piece is told by comparing lines, the easier
  route, so it errs both ways: a piece rewritten as it moved is missed, and a new function copied from a refused one is taken for its
  piece. A missed piece still has the 100-line bar.
- `one_step_reason`: a function with no second step has nothing to split, and a true split may leave one step longer than 70 lines;
  without the escape either would be cut where there is no step. It does not reach the 100-line cap, which has an exception of
  its own. On a trimmed function of several steps the reason is false, and a reader of the change sees it.
- `refusal_remembered`: the tree's own file, `rust-checks/fn-refused.json` under its git directory, is kept by the task and the time it
  was handed the tree, because a pool tree goes from task to task and one builder's refusal is not the next one's. The starting text is
  read because the lane's lint refuses in a tree of its own: the builder sent to mend it has a tree with no refusal written in it, but
  the long function stands in what it was handed.
  - So the lower bar ends with the task: a function split to under 70 lines may grow to 100 again in a later one.
- `asked_of_the_mender`: these are the checks of a builder mending a refused function, and the ask takes no compile, so it comes before
  what does. The lane runs `make lint-fix` in a tree no builder holds only to apply the machine fixes; nobody splits a function
  there. A builder's own checks leave length out because it is lint, which promotion asks: a builder first meets the refusal when a
  repair is handed to it.
