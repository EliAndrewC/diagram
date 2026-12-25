- `bash docs/process/FLOW_TEST_EXTENDED_WITH_LANE/measurements/flow-test-share.sh <since> <until>` counts, by UTC month, the commits headed by a task
  id that change a line of code, comments aside, outside the tests of the `land*`, `lane*` and `task_tick` crates, and how many of them change
  a file of the flow test too. `LIST=1` names the rest.
- The bound: a crate split, a rename or a change no case could show is counted with the rest, so the difference is no count of cases owed.
  Before the crates were split, the tick's code stood in the `task` crate, which is not read.
