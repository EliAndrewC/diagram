# Whether `l7r_guard_command_rules` is cut in two for its test program (S2263)

2026-12-28. **Answer**: no. One crate uses all of it, and both halves' tests need nearly the same crates, so by `users_not_lines` it stays
whole. The saving does not argue against that: since its tests are compiled unoptimized (S1594) it is about 10 minutes a day by the model.

The cut weighed is S2237's: `gate_hooks`, `guard_file_hooks`, `make_only_hooks` and `shell_check_hooks` (8.7k lines with their tests) below the
other five guards (12.8k). Nothing was compiled.

## Who uses which half

- `l7r_guard` is the only crate that builds on it, and it names all nine guards.
- The crates' own tests are a user where a group of them alone needs many other crates. Here the low half needs 13 crates and the high half
  14. Only `l7r_guard_run_state` and `l7r_set_down` are needed by the high half alone, and only `l7r_paths` by the low.
- The high half is built on the low one: three of its guards call `guard_file_hooks` or `make_only_hooks`.

## What it would have spared

`replay.txt`, by `replay.py`: the commits on staging and develop to `rust/`, and the builds logged by builders' trees, in each span. Minutes are of single compiles.

| from, to (UTC) | its compiles, minutes | spared by the model | of all builders' minutes | at the trial's rate |
|---|---|---|---|---|
| 12-25 22:00, 12-28 04:00 (S2237's hours) | 95.8 | 33.8 | 0.49% | 0.36% |
| 12-25 22:00, 12-26 12:00 (before S1594) | 56.1 | 20.1 | 0.68% | 0.49% |
| 12-26 12:00, 12-28 05:30 (since S1594) | 48.4 | 17.5 | 0.42% | 0.31% |
| 12-27 00:00, 12-28 05:30 (a quiet part of that) | 22.4 | 10.1 | 0.81% | 0.59% |

- The least cut ever built saved 0.45%. This one falls on either side of that as the hours are chosen, so the replay alone settles nothing.
- S1594 landed at 12-26 11:09. A compile of this test program took a median 79 to 81 s before it and 4 to 27 s after (`by_hours.txt`).
  So 20 of S2237's 34 minutes come from the 14 hours before it, and the 15 minutes a day filed with this task is about 10 now, 7 at the trial's rate.
- In changes of 1 to 10 code lines it spares 1.8 minutes in the 41 hours since, not 4.
- "The trial's rate" is S2237's timed saving over its modeled one, 51 of 70, taken over from another crate.

## Limits

- Logs with compile seconds go back to 2026-12-25 22:00 only, so no whole week could be replayed.
- The model is by lines, 1 second a compile taken as fixed (a GUESS), and leaves out the smaller library build an edit of one half would need.
- S2264 (`l7r_guard_run_state`) has the same fault in its figure: S1906 made that crate's tests unoptimized at 12-26 12:37, inside the hours it was priced on.
- `replay.py` reads the lines and crates from the tree at `f04f6bb94a`.
