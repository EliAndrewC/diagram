- `measure.py <git common dir>/l7r-lane/lane.jsonl <N>`: over the last N changes to reach main (the lane log's `landed` and `direct`
  lines, a change one hand-in), the landing gate's runs, those red, those red in coverage (a `cover-run` or `cover-build` unit), and
  the changes that took the direct route. A window opens at the line that completes N, so it can hold a few more.
- A `git grep` for the forms that leave code out of the coverage build, each hit read for whether it is on a test.
- Not seen: a line the floor passed that no test asserts on (it counts a line run, not a line checked), and a coverage red a later
  gate met because the direct route had put it on main, which the log names in words alone.
- `2026-11-28/t575-load-flakes/` - logs and scripts of 451 T575's runs of an instrumented test program beside loops that write to the disk.
