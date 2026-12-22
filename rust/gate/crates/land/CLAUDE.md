# `land`: the command line of `l7r-gate land`

Thin: it parses and hands on. The work is in five crates beside it, each with its own `CLAUDE.md`:

| crate | what is there |
|---|---|
| `land_hand_in` | the hand-in, `make builder-done` |
| `land_filing` | what goes onto `staging` or `develop` without a builder's tree: `make file-staged`, `make tick`, `make file-pages` |
| `land_run` | the landing on main, `make land` |
| `land_carry` | the merge rules under all three: a commit carried, main taken into `staging`, a change ejected |
| `land_base` | what they all read: the two branches moved, unfinished git work, duplicate task ids |

Here, under `src/`:

- `verbs.rs`: every `--flag` that is not a landing, and the function it calls. Start here from a command.
- `lane_door.rs`: what `l7r-gate land` and `l7r-gate tick` ask of the lane, as the trait `LaneSteps`; the binary answers it in
  `rust/gate/src/lane_steps.rs`. This crate names no lane crate.
- `doors.rs`: the hand-in and the landing with their variables passed in, for the lane crate's flow test (`lane/src/flow/tests/`).
