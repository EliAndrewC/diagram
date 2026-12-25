Each step of the lane had its own tests and passed them, and the faults stood between the steps: one step wrote what the next did not
expect. A test of one step cannot show that. The GM asked that a change be shown to work with the other pieces before it is called done.

- `steps_run_for_real`: the faults to be found stood between the real steps, so the real ones are run. The gate's long runs are stood in
  for, each by the seam its own crate's tests use. Why the line is drawn at them is not recorded.
  - What only a stand-in answers is not tested here: a red of the real gate, or of the push to `main`, is found by the lane itself.
- `lane_change_extends_flow`: the test shows only the ways of failing it has a case for, so a step changed without one is untested where
  it meets the next. Why the case goes in the same commit, and not in a later one, is not recorded.
  - The line asks for "the case it changes or adds", so a change with none to change or add owes none. This is the card's reading of it.
  - It is a line builders read, and no check on what a commit changes: the line was the simpler of the two.
  - So a change can land without a case, and nothing says so. How often is in the measurement of `history.md`, which cannot tell a
    change that owed a case from one that did not.
- `red_case_names_its_fix`: the test was written before the faults it shows were fixed. Under `#[ignore]` a
  red case could land first, and its fix, taking the line out, runs it green in its own hand-in. None stands so on 2026-12-25.
