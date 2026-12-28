A change to a step of the lane extends the flow test, which runs the real steps on a scratch repository

The flow test is `rust/gate/crates/lane_flow/src/flow/`, a crate of tests alone, above the lane's. Which case shows which step is the table of that
folder's `CLAUDE.md`.

**Asked, not refused**, so there is no escape:

- `steps_run_for_real`: each case runs the lane's own code for the hand-in, the filing, the promotion, the landing, the ejection and
  the tick, with real git, on a scratch repository with a bare origin, `main`, `staging` and `develop`. Stand-ins take the place
  only of the gate's tools and long runs, the push to `main` and the programs a runner starts, such as a builder. Nothing refuses a
  case that stubs more: its writer runs the real step instead.
- `lane_change_extends_flow`: a change to the lane or to one of those steps changes the case it alters, or adds one, in the same
  commit. `make builder-checks` tells it to the builder whose change has no flow case, and refuses nothing. A change that alters nothing a case could show, such as a
  comment, a renamed item or a crate split, owes none.
- `red_case_names_its_fix`: a case that is red on the code as it stands lands under `#[ignore]`, naming the task that will fix it, and that
  task takes the line out. A case is never left out for being red.
